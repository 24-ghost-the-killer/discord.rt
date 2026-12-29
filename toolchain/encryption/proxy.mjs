// Calls the bot of tests/endpoint through a proxy: as Discord does, and as somebody who means harm.
import crypto from "node:crypto";
import http2 from "node:http2";
import https from "node:https";
import net from "node:net";
import tls from "node:tls";
import dns from "node:dns/promises";

const proxy = process.argv[2];
const NAME = "bot.example.com";
const { address } = await dns.lookup(proxy);
// The first example of RFC 8032, which everybody knows.
const seed = Buffer.from("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60", "hex");
const key = crypto.createPrivateKey({ key: Buffer.concat([Buffer.from("302e020100300506032b657004220420", "hex"), seed]), format: "der", type: "pkcs8" });
const secure = { host: address, port: 443, servername: NAME, rejectUnauthorized: false };
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

function signed(body, time = Math.floor(Date.now() / 1000)) {
  const signature = crypto.sign(null, Buffer.concat([Buffer.from(String(time)), Buffer.from(body)]), key).toString("hex");
  return { "content-type": "application/json", "x-signature-ed25519": signature, "x-signature-timestamp": String(time) };
}

function call(method, path, headers = {}, body = null, { agent, parts, first } = {}) {
  return new Promise((done, fail) => {
    const request = https.request({ ...secure, method, path, agent, headers: { host: NAME, ...headers } }, (answer) => {
      const all = [];
      answer.on("data", (it) => all.push(it));
      answer.on("end", () => done({ status: answer.statusCode, headers: answer.headers, body: Buffer.concat(all).toString() }));
      answer.on("error", fail);
    });
    request.on("error", fail);
    request.setTimeout(20000, () => request.destroy(new Error("no answer in 20 s")));
    (async () => {
      if (first) await first(request);
      if (parts) {
        for (const part of parts) {
          request.write(part);
          await sleep(20);
        }
        request.end();
      } else if (body === null) request.end();
      else request.end(body);
    })();
  });
}
const post = (body, headers = signed(body), more = {}) => call("POST", "/", { "content-length": Buffer.byteLength(body), ...headers }, body, more);

/** Sends bytes as they are, and gives all that comes back in the time. */
function raw(bytes, wait = 3000) {
  return new Promise((done) => {
    const line = tls.connect({ ...secure, ALPNProtocols: ["http/1.1"] }, () => line.write(bytes));
    let all = "";
    line.on("data", (it) => (all += it));
    const end = () => { line.destroy(); done(all); };
    line.on("error", end);
    line.on("close", end);
    setTimeout(end, wait);
  });
}

let bad = 0;
async function check(what, run) {
  let why;
  try { why = await run(); } catch (error) { why = String(error); }
  if (why === undefined || why === true) return console.log(`${proxy}: ok, ${what}`);
  bad += 1;
  console.log(`${proxy}: WRONG, ${what}: ${JSON.stringify(why)?.slice(0, 300)}`);
}

const ping = (more = {}) => JSON.stringify({ type: 1, id: String(crypto.randomInt(2 ** 40)), application_id: "1", token: "t", version: 1, ...more });
const is = (answer, status, body) => (answer.status === status && (body === undefined || answer.body === body)) || answer;
const isPong = (answer) => (answer.status === 200 && JSON.parse(answer.body).type === 1) || answer;

for (let i = 0; ; i++) {
  try { if ((await call("GET", "/hello")).status === 200) break; } catch {}
  if (i > 60) throw new Error("the bot isn't there");
  await sleep(500);
}

await check("Discord's ping", async () => isPong(await post(ping())));
await check("a ping with strange letters and spaces, which has to stay as it is", async () => isPong(await post(ping({ x: "æøå 🎉 \u0000 \\ %2F+&" }).replaceAll(",", " ,\r\n\t"))));
await check("a wrong signature", async () => is(await post(ping(), { ...signed("something else") }), 401));
await check("no signature", async () => is(await post(ping(), {}), 401));
await check("an old one", async () => { const body = ping(); return is(await post(body, signed(body, Math.floor(Date.now() / 1000) - 700)), 401); });
await check("a body without a length, in chunks", async () => { const body = ping({ x: "y".repeat(3000) }); return isPong(await call("POST", "/", signed(body), null, { parts: body.match(/[^]{1,700}/g) })); });
await check("a body that waits for `100 Continue`", async () => {
  const body = ping();
  const first = (request) => { request.flushHeaders(); return new Promise((done) => { request.once("continue", done); setTimeout(done, 1500); }); };
  return isPong(await post(body, { ...signed(body), expect: "100-continue" }, { first }));
});
await check("one of 60 KB", async () => isPong(await post(ping({ x: "ø".repeat(30000) }))));
await check("one of nearly 1 MB", async () => isPong(await post(ping({ x: "y".repeat(1000000) }))));
await check("one of 3 MB, which is too large", async () => {
  try { const it = await post(ping({ x: "y".repeat(3000000) })); return [400, 413].includes(it.status) || it; } catch (error) { return ["EPIPE", "ECONNRESET"].includes(error.code) || error.code; }
});
await check("60 pings one after the other on one connection", async () => {
  const agent = new https.Agent({ keepAlive: true, maxSockets: 1 });
  for (let i = 0; i < 60; i++) { const it = isPong(await post(ping(), undefined, { agent })); if (it !== true) return [i, it]; }
  agent.destroy();
});
await check("150 at the same time", async () => {
  const all = await Promise.all(Array.from({ length: 150 }, () => post(ping()).then(isPong, String)));
  return all.every((it) => it === true) || all.filter((it) => it !== true);
});
await check("40 at the same time over HTTP/2", async () => {
  const line = http2.connect(`https://${NAME}`, { ...secure, createConnection: () => tls.connect({ ...secure, ALPNProtocols: ["h2"] }) });
  const all = await Promise.all(Array.from({ length: 40 }, () => new Promise((done) => {
    const body = ping();
    const it = line.request({ ":method": "POST", ":path": "/", ...signed(body) });
    let status, text = "";
    it.on("response", (headers) => (status = headers[":status"]));
    it.on("data", (part) => (text += part));
    it.on("end", () => done(status === 200 && JSON.parse(text).type === 1));
    it.on("error", (error) => done(String(error)));
    it.end(body);
  })));
  line.close();
  return all.every((it) => it === true) || all.filter((it) => it !== true);
});
await check("a page, with what a visitor says in it", async () => {
  const it = await call("GET", "/hello?name=" + encodeURIComponent("<b>ø & co</b>"));
  return (it.status === 200 && it.body.includes("&lt;b&gt;ø &amp; co&lt;/b&gt;") && it.headers["x-content-type-options"] === "nosniff" && it.headers["cache-control"] === "no-store") || it;
});
await check("a page that isn't there", async () => is(await call("GET", "/nothing"), 404));

// Two lengths, or one within the other: the proxy and the bot must not see different requests.
const hidden = "GET /hello?name=hidden HTTP/1.1\r\nHost: bot.example.com\r\n\r\n";
const head = `POST /hello HTTP/1.1\r\nHost: ${NAME}\r\n`;
const smuggled = [
  `${head}Content-Length: ${hidden.length + 5}\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n${hidden}`,
  `${head}Content-Length: 4\r\nTransfer-Encoding: chunked\r\n\r\n${hidden.length.toString(16)}\r\n${hidden}\r\n0\r\n\r\n`,
  `${head}Transfer-Encoding: xchunked\r\nContent-Length: 5\r\n\r\n0\r\n\r\n${hidden}`,
  `${head}Transfer-Encoding : chunked\r\nContent-Length: 5\r\n\r\n0\r\n\r\n${hidden}`,
  `${head}Content-Length: 0\r\nContent-Length: ${hidden.length}\r\n\r\n${hidden}`,
  `${head}Content-Length: 1\r\n\r\nx`,
  `GET /hello?name=x%0d%0aX-Signature-Ed25519:%20y HTTP/1.1\r\nHost: ${NAME}\r\nConnection: close\r\n\r\n`,
];
for (const [i, bytes] of smuggled.entries()) {
  await check(`request number ${i + 1} that could hide another`, async () => {
    const answer = await raw(bytes);
    // A proxy may see the second as one of its own, since the visitor may send two. But no request may get two answers.
    const count = (answer.match(/HTTP\/1\.1 \d/g) ?? []).length;
    return count <= 1 + bytes.split("GET /hello?name=hidden").length - 1 || answer;
  });
}
await check("Discord's ping after those", async () => isPong(await post(ping())));

await check("Discord's ping while 400 others say nothing or half a request", async () => {
  const lines = Array.from({ length: 400 }, (_, i) => {
    const line = tls.connect(secure, () => i % 2 && line.write(`POST / HTTP/1.1\r\nHost: ${NAME}\r\nContent-Length: 500\r\n\r\nhalf`));
    line.on("error", () => {});
    return line;
  });
  await sleep(2500);
  const all = [];
  for (let i = 0; i < 10; i++) {
    const start = Date.now();
    all.push(await post(ping()).then(isPong, String));
    all.push(Date.now() - start < 3000 || Date.now() - start);
  }
  lines.forEach((it) => it.destroy());
  return all.every((it) => it === true) || all;
});
await sleep(500);
await check("Discord's ping after all that", async () => isPong(await post(ping())));
process.exit(bad ? 1 : 0);
