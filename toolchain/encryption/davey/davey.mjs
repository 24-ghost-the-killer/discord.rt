// The users with davey in the calls of tests/davey. It does what that program says, a line at a time.
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { createRequire } from 'node:module';

const { DAVESession, MediaType } = createRequire('/w/')('@snazzah/davey');
const hex = (bytes) => 'x' + Buffer.from(bytes ?? []).toString('hex');
const bytes = (text) => Buffer.from(text.slice(1), 'hex');
const sessions = new Map();

const does = {
  new(user, channel) {
    sessions.set(user, new DAVESession(1, user, channel));
    return hex(sessions.get(user).getSerializedKeyPackage());
  },
  again(user, channel) {
    sessions.get(user).reinit(1, user, channel);
    return hex(sessions.get(user).getSerializedKeyPackage());
  },
  sender: (user, body) => void sessions.get(user).setExternalSender(bytes(body)),
  proposals(user, kind, body, users) {
    const { commit, welcome } = sessions.get(user).processProposals(Number(kind), bytes(body), users.split(','));
    return hex(commit ? Buffer.concat([commit, welcome ?? Buffer.alloc(0)]) : []);
  },
  // It is false for a commit that davey leaves out.
  commit(user, id, body) {
    const is_new = sessions.get(user).processCommit(bytes(body));
    if (is_new) does.prepare(user, id, 1);
    return String(is_new);
  },
  welcome(user, id, body, users) {
    sessions.get(user).processWelcome(bytes(body), users.split(','));
    does.prepare(user, id, 1);
    return 'true';
  },
  prepare(user, id, version) {
    sessions.get(user).prepareTransition(Number(id), Number(version));
    if (Number(id) === 0) does.execute(user, id);
  },
  execute: (user, id) => void sessions.get(user).executeTransition(Number(id)),
  seal: (user, text) => hex(sessions.get(user).encryptOpus(bytes(text))),
  open: (user, from, frame) => hex(sessions.get(user).decrypt(from, MediaType?.AUDIO ?? 0, bytes(frame))),
  code: (user) => sessions.get(user).voicePrivacyCode,
  forget: (user) => void sessions.delete(user),
};

const child = spawn(process.argv[2], process.argv.slice(3), { stdio: ['pipe', 'pipe', 'inherit'] });
for await (const line of createInterface({ input: child.stdout })) {
  const [what, ...rest] = line.split(' ');
  let answer;
  if (what === 'done') console.log(rest.join(' '));
  try {
    answer = does[what]?.(...rest) ?? 'x';
  } catch (error) {
    answer = '!' + String(error.message ?? error).replaceAll('\n', ' ');
  }
  if (process.env.TRACE) console.error('>', line.slice(0, 90), '=>', answer.slice(0, 70));
  child.stdin.write(answer + '\n');
}
if (child.exitCode === null) await new Promise((is) => child.on('exit', is));
process.exit(child.exitCode ?? 1);
