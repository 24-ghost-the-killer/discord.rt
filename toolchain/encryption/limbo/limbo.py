"""`limbo.py write CASES OUT` turns limbo.json into lines that a Rattle program can read without a JSON parser. `limbo.py compare RESULTS REASONS`
says where the library and limbo disagree, and fails if there is no reason for it."""
import base64, collections, datetime, fnmatch, json, re, sys


def certificates(pem):
    return [base64.b64decode(''.join(it.split())).hex() for it in re.findall('-----BEGIN CERTIFICATE-----(.*?)-----END CERTIFICATE-----', pem, re.S)]


def write(cases, out):
    with open(out, 'w') as out:
        for case in json.load(open(cases))['testcases']:
            if case['validation_kind'] != 'SERVER':
                continue
            time = case['validation_time']
            time = int(datetime.datetime.fromisoformat(time.replace('Z', '+00:00')).timestamp()) if time else 0
            name = case['expected_peer_name'] or {'kind': 'none', 'value': ''}
            roots = '\n'.join(it.strip() for it in case['trusted_certs'])
            chain = certificates(case['peer_certificate']) + [one for it in case['untrusted_intermediates'] for one in certificates(it)]
            out.write('\t'.join([case['id'], case['expected_result'], str(time), name['kind'], name['value'], roots.encode().hex(), ','.join(chain)]) + '\n')


def compare(results, reasons):
    reasons = json.load(open(reasons))
    count, unknown, total = collections.Counter(), 0, 0
    for line in open(results):
        id, wanted, _, _, result = line.rstrip('\n').split('\t')
        total += 1
        is_accepted = result == 'accepted'
        if is_accepted == (wanted == 'SUCCESS'):
            continue
        kind = 'accepted' if is_accepted else 'refused'
        reason = next((why for pattern, why in reasons[kind].items() if fnmatch.fnmatchcase(id, pattern)), None)
        if reason is None:
            unknown += 1
            print(f'NEW: {id} is {result}, but limbo says {wanted}')
        count[kind, reason] += 1
    print(f'{total} cases, and {total - sum(count.values())} are as limbo says')
    for kind in ['accepted', 'refused']:
        print(f'{sum(n for (it, _), n in count.items() if it == kind)} are {kind} here and not there:')
        for (it, reason), n in count.most_common():
            if it == kind:
                print(f'  {n:4} {reason}')
    # An empty file would have no disagreement either.
    sys.exit(1 if unknown or total < 9000 else 0)


{'write': write, 'compare': compare}[sys.argv[1]](*sys.argv[2:])
