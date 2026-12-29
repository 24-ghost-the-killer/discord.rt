"""Compares library/discord_rt/src/generated with Discord's OpenAPI file, without the generator that wrote it.

    python3 toolchain/api/compare.py [OPENAPI]

It reads the finished code. So a mistake in the generator shows here, and doesn't check itself. It says each difference in a line, and
ends with status 1 if there is one that EXPECTED doesn't have.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = json.loads(Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "codegen/openapi.json").read_text())
CODE = ROOT / "library/discord_rt/src/generated"
SCHEMAS = SPEC["components"]["schemas"]
NAMES = json.loads((ROOT / "codegen/names.json").read_text())
# Where Discord's documentation and its file don't agree, the documentation counts. names.json has these places too.
ALIASES = {our: their for their, our in NAMES["inputs"].items()}
# Differences that are meant, and why.
EXPECTED = {
    "CreateInvite: target_users_file is missing": "it is a file, so `set_invite_targets` in src/rest/invites.rt sends it",
    "CreateThread: applied_tags is missing": "only posts of forums have them, and `create_post` in src/rest/channels.rt sends them",
    "CreateThread: message is missing": "the same",
    "UpdateChannel: icon is missing": "only group messages have one, and no bot can be in them",
    "WidgetMember.avatar: it isn't read": "Discord always sends null",
}
problems, counts = [], {}


def count(what, number=1):
    counts[what] = counts.get(what, 0) + number


def say(text):
    problems.append(text)


def resolve(schema):
    while "$ref" in schema:
        schema = SCHEMAS[schema["$ref"].rsplit("/", 1)[1]]
    return schema


def variants(schema):
    """All that a value may be, without references and choices."""
    schema = resolve(schema)
    out = []
    for key in ("oneOf", "anyOf"):
        for it in schema.get(key, []):
            if "const" not in it:
                out += variants(it)
    if out:
        return out
    if "allOf" in schema:
        whole = {"type": "object", "properties": {}, "required": []}
        for part in schema["allOf"]:
            for it in variants(part):
                if "properties" not in it:
                    return [it]
                whole["properties"].update(it["properties"])
                whole["required"] += it.get("required", [])
        return [whole]
    return [schema]


def kinds(schema):
    """The JSON types that a value may have, with `id` and `decimal` for those that look like others."""
    out = set()
    for it in variants(schema):
        for kind in [it.get("type")] if not isinstance(it.get("type"), list) else it["type"]:
            if kind == "string" and it.get("format") == "snowflake":
                kind = "id"
            if kind is None and ("properties" in it or "additionalProperties" in it):
                kind = "object"
            out.add(kind)
    raw = resolve(schema)
    for one in raw.get("oneOf", []) + raw.get("anyOf", []):
        if one.get("type") == "null":
            out.add("null")
    return out


def fields(schema):
    """Each field with its schemas, and those that are in every variant."""
    all_fields, always = {}, None
    for it in variants(schema):
        if it.get("type") == "null":
            continue
        for name, value in it.get("properties", {}).items():
            all_fields.setdefault(name, []).append(value)
        always = set(it.get("required", [])) if always is None else always & set(it.get("required", []))
    return all_fields, always or set()


operations = {}
for path, methods in SPEC["paths"].items():
    for method, it in methods.items():
        if method in ("get", "post", "put", "patch", "delete"):
            operations[method.upper(), path] = {**it, "all": methods.get("parameters", []) + it.get("parameters", [])}


def body_of(operation):
    content = operation.get("requestBody", {}).get("content", {})
    return [it["schema"] for it in content.values()]


# ---- Endpoints: method, path, how its parts are written, and what is done with the answer

endpoints = (CODE / "endpoints.rt").read_text()
used = {}
for part in re.split(r"\n    pub fn ", endpoints)[1:]:
    name = re.match(r"\w+", part)[0]
    code = part.split("\n    }\n", 1)[0]
    before = endpoints[: endpoints.index("\n    pub fn " + part[:60])]
    told = re.findall(r"/// `([A-Z]+) (/[^`]*)`", before)[-1]
    count("endpoints")
    if told not in operations:
        say(f"{name}: Discord has no {told}")
        continue
    operation = operations[told]
    used[name] = operation
    method, path = told
    sent = re.search(r'"(GET|POST|PUT|PATCH|DELETE)"', code)
    if not sent or sent[1] != method:
        say(f"{name}: it doesn't send {method}")
    written = re.search(r'format!\("(/[^"]*)"', code)
    fixed = dict(re.findall(r"[?&](\w+)=(\w+)", written[1])) if written else {}
    for field, value in fixed.items():
        found = [it for it in operation["all"] if it["in"] == "query" and it["name"] == field]
        if not found or value != "true" or "boolean" not in kinds(found[0]["schema"]):
            say(f"{name}: Discord has no setting {field}={value} in the query")
    if not written or re.sub(r"\{\w+\}", "{}", written[1].split("?")[0]) != re.sub(r"\{\w+\}", "{}", path):
        say(f"{name}: its path is {written and written[1]}, and not {path}")
    ours, theirs = re.findall(r"\{(\w+)\}", written[1]), re.findall(r"\{(\w+)\}", path)
    takes = dict(re.findall(r"(\w+): (&?\w+)", code.split("->")[0]))
    for our, their in zip(ours, theirs):
        kind = kinds(next(it for it in operation["all"] if it["name"] == their and it["in"] == "path")["schema"])
        if kind == {"id"} and takes.get(our) != "u64":
            say(f"{name}: {our} is an id, and it takes {takes.get(our)}")
        if "string" in kind and takes.get(our) == "&str" and f"let {our} = encode({our});" not in code:
            say(f"{name}: {our} isn't encoded, so it could change the path")
        if takes.get(our) not in ("u64", "&str") and "encode(" not in code:
            say(f"{name}: {our} has the type {takes.get(our)}")
    # The words of the path that aren't ids are the same, so the names of the ids have to be in the same order.
    if [it for it in ours if it.endswith("_id")] != [it for it in theirs if it.endswith("_id")]:
        for our, their in zip(ours, theirs):
            if their not in (our, ALIASES.get(our)) and our.endswith("_id") and their.endswith("_id"):
                say(f"{name}: {our} stands where Discord wants {their}")
    good = [it for status, it in operation["responses"].items() if status.startswith("2") and status != "204"]
    schemas = [content["schema"] for it in good for content in resolve(it).get("content", {}).values()]
    if not schemas and re.search(r"\bread(_list)?\(", code):
        say(f"{name}: it reads an answer, and Discord gives none")
    if schemas and "204" in operation["responses"] and re.search(r"\bread\(", code) and operation["operationId"] not in NAMES["never_empty"]:
        say(f"{name}: the answer can be empty, and it doesn't expect that")
    for schema in schemas:
        within = re.search(r'\.get\("(\w+)"\)\.clone\(\)', code)
        if within:
            inner = fields(schema)[0].get(within[1])
            if not inner:
                say(f"{name}: the answer has no {within[1]}")
                continue
            schema = inner[0]
        is_list = "array" in kinds(schema)
        if is_list and re.search(r"\bread(_maybe)?\(", code) or not is_list and "read_list(" in code:
            say(f"{name}: the answer is {'a list' if is_list else 'no list'}")
    asked = {it["name"] for it in operation["all"] if it["in"] == "query"} - set(fixed) - set(NAMES["left_out"])
    if ("with_query" in code) != bool(asked):
        say(f"{name}: Discord has these settings in the query: {sorted(asked)}")

# ---- Requests: each field that can be set

WRITES = [
    (r"Value::from_u64\(", {"integer"}),
    (r"Value::from_i64\(", {"integer"}),
    (r"from_decimal\(", {"number"}),
    (r"Value::from_text\(", {"string"}),
    (r"Value::from_id\(", {"id"}),
    (r"Value::Bool\(", {"boolean"}),
    (r"(ids|numbers|texts|values)\(", {"array"}),
]
# Whole numbers of bits. Discord's documentation has them as texts, since they can be too large for a number of JSON.
BITS = set(NAMES["bits"])


def check_field(where, field, code, schemas):
    kind = set().union(*(kinds(it) for it in schemas)) - {"null", None}
    for pattern, wanted in WRITES:
        if re.match(pattern, code):
            is_text_of_bits = field in BITS and kind & {"string", "integer"} and "from_id" in pattern
            if not kind & wanted and not is_text_of_bits:
                say(f"{where}.{field}: it sends {code.split('(')[0]}, and Discord wants {sorted(kind)}")
            return


requests = (CODE / "requests.rt").read_text()
unknown = []
for part in re.split(r"\n(?=/// )", requests):
    head = re.search(r"/// What `Rest::(\w+)` (?:sends|looks for)", part)
    struct = re.search(r"pub struct (\w+)", part)
    if not struct:
        continue
    found = dict(re.findall(r'self\.set\("(\w+)", (.*)\)\n', part))
    start = re.search(r"let value = Value::object\(\)(.*?);\n", part, re.S)
    needed = dict(re.findall(r'\.with\("(\w+)", (.*?)\)(?=\.with|$|\n)', start[1] if start else ""))
    named = [it for it in re.findall(r"`(\w+)`", part.split("\n", 1)[0]) if it in SCHEMAS]
    if head and head[1] in used:
        operation = used[head[1]]
    elif not named:
        unknown.append(struct[1])
        continue
    count("requests")
    if named:
        theirs, always = {}, None
        for schema in named:
            some, required = fields(SCHEMAS[schema])
            for name, value in some.items():
                theirs.setdefault(name, []).extend(value)
            always = required if always is None else always & required
    elif struct[1].endswith("Query"):
        theirs = {it["name"]: [it["schema"]] for it in operation["all"] if it["in"] == "query"}
        always = {it["name"] for it in operation["all"] if it["in"] == "query" and it.get("required")}
    else:
        theirs, always = {}, None
        for schema in body_of(operation):
            some, required = fields(schema)
            if "array" in kinds(schema):
                some, required = fields(variants(schema)[0]["items"])
            for name, value in some.items():
                theirs.setdefault(name, []).extend(value)
            always = required if always is None else always & required
        always = always or set()
    for field, code in {**found, **needed}.items():
        count("fields that are sent")
        if field not in theirs:
            say(f"{struct[1]}: Discord has no field {field}")
        else:
            check_field(struct[1], field, code, theirs[field])
    # `endpoints.rt` always sends the ones in `always`, which was checked there.
    for field in theirs.keys() - set(NAMES["always"]) - set(NAMES["left_out"]):
        if field not in found and field not in needed:
            say(f"{struct[1]}: {field} is missing")
    for field in always - set(needed):
        if "null" not in set().union(*(kinds(it) for it in theirs[field])):
            say(f"{struct[1]}: {field} has to be there, and `new` doesn't ask for it")

# ---- Models: each field that is read

READS = [
    (r'text\(value, "', {"string"}),
    (r'owned\(value', {"string"}),
    (r'decimal\(value', {"number", "integer"}),
    (r'value\.get\("\w+"\)\.as_id\(\)', {"id"}),
    (r'value\.get\("\w+"\)\.as_u64\(\)', {"integer"}),
    (r'value\.get\("\w+"\)\.as_i64\(\)', {"integer"}),
    (r'value\.get\("\w+"\)\.as_bool\(\)', {"boolean"}),
    (r'items\(', {"array"}),
]
models = (CODE / "models.rt").read_text()
for part in re.split(r"\n(?=/// Discord's )", models)[1:]:
    first, struct = part.split("\n", 1)[0], re.search(r"pub struct (\w+)", part)
    schemas = [it for it in re.findall(r"`(\w+)`", first) if it in SCHEMAS]
    if not struct or not schemas:
        say(f"no schema for {first[:80]}")
        continue
    count("models")
    theirs, always = {}, None
    for schema in schemas:
        some, required = fields(SCHEMAS[schema])
        for name, value in some.items():
            theirs.setdefault(name, []).extend(value)
        always = required if always is None else always & required
    body = part[part.index("pub fn from_json"):].split("\n    }\n", 1)[0]
    for our, code in re.findall(r"\n            (\w+): (.*),(?=\n)", body):
        for field in re.findall(r'(?:get\(|text\(value, )"(\w+)"', code)[:1]:
            count("fields that are read")
            place = f"{struct[1]}.{field}"
            if field not in theirs:
                say(f"{place}: Discord has no such field")
                continue
            kind = set().union(*(kinds(it) for it in theirs[field]))
            may_be_missing = field not in always or "null" in kind
            if code.endswith("?") and may_be_missing and place not in NAMES["required"]:
                say(f"{place}: it may be missing, and then the whole {struct[1]} can't be read")
            for pattern, wanted in READS:
                if re.match(pattern, code) and not kind & wanted and not (field in BITS and "string" in kind):
                    say(f"{place}: it reads {code}, and Discord sends {sorted(str(it) for it in kind)}")
    read = set(re.findall(r'"(\w+)"', body))
    for field in theirs:
        if field not in read:
            say(f"{struct[1]}.{field}: it isn't read")

# ---- Enums: each number and word

enums = (CODE / "enums.rt").read_text()
for part in re.split(r"\n(?=/// Discord's )", enums)[1:]:
    first, name = part.split("\n", 1)[0], re.search(r"pub enum (\w+)", part)
    schemas = [it for it in re.findall(r"`(\w+)`", first) if it in SCHEMAS]
    if not name or not schemas:
        say(f"no schema for {first[:80]}")
        continue
    count("enums")
    theirs = {str(it["const"]) for schema in schemas for it in SCHEMAS[schema].get("oneOf", []) if "const" in it}
    ours = set(re.findall(r'\n            "?([\w.-]+)"? => ' + name[1] + "::", part)) - {"other"}
    back = set(re.findall(name[1] + r'::\w+ => "?([\w.-]+)"?,', part))
    for it in sorted(theirs ^ ours):
        say(f"{name[1]}: {it} is only in {'Discord' if it in theirs else 'the library'}")
    if back and back != ours:
        say(f"{name[1]}: what it writes isn't what it reads: {sorted(back ^ ours)}")
    count("values of enums", len(ours))

problems = [it for it in problems if it not in EXPECTED]
for it in problems:
    print(it)
print("not compared:", ", ".join(unknown) or "nothing")
print(", ".join(f"{number} {what}" for what, number in counts.items()))
print(f"{len(problems)} differences")
sys.exit(1 if problems else 0)
