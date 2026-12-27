# The example bot

It uses every part of the library that a bot can use so far, so you can try all of it on the real Discord. **Use a new bot and a new server for this**, not ones that people use: some commands kick, ban and delete.

## 1. Make the bot at Discord

1. Open the [developer portal](https://discord.com/developers/applications) and press **New Application**.
2. On the page **Bot**, press **Reset Token** and copy the token. Whoever has it controls the bot, so show it to nobody.
3. On the same page, turn on **Server Members Intent** and **Message Content Intent**, and save. Without them, Discord refuses the bot.

## 2. Fill in `.env`

In `examples/bot/.env`, with no quotes and no spaces:

```
DISCORD_TOKEN=your-token
GUILD_ID=the-id-of-your-test-server
```

The bot does nothing in any other server. If you don't know its id, leave `GUILD_ID` out: the bot then prints the id of each server that it is in.

Git ignores this file. If it isn't there, copy `.env.example`.

## 3. Start it

Docker has to run. Then:

```
examples/bot/run.sh
```

It builds the bot, starts it, and prints a link. Open the link to add the bot to your server. The commands are there at once. At each start it removes old commands that the same bot still had, such as those of another program with the same token, and the terminal names them. **That includes its commands for all servers, which are then gone from every server.** To keep those, put `KEEP_GLOBAL_COMMANDS=yes` in `.env`. Commands of other bots stay. Ctrl-C stops the bot.

## 4. Try it

Start with `/testall`, in a channel that the bot can see. It runs the five tests below one after the other, which takes a few minutes, and deletes what it makes.

**Then it writes `build/report/report.md`**, and attaches the same file to its answer. The report says what failed and why, and lists every check. It has names of your channels in it, but no token. If something failed, the terminal may say more.

| Command | What it tries |
|---|---|
| `/testall` | All five tests below, with a report |
| `/messagetest` | 30 checks of forwarded, silent, spoken and voice messages, stickers, replies and embeds |
| `/selftest` | 65 checks of messages, blocks, reactions, files, channels, members, errors and events |
| `/servertest` | 84 checks of channels, threads, roles, polls, pins, invites, webhooks, planned events, AutoMod, emojis, stickers and the audit log. It deletes all it makes |
| `/cachetest` | 29 checks or more that compare what the bot remembers with what Discord says: channels, roles, members, messages and permissions |
| `/datatest` | 110 checks of the fields of what Discord sends, long lists, old values, collectors, limits, also those that processes share, questions for members and the latency |
| `/voicetest` | Voice: join a voice channel first. The bot comes, plays a tune of 2.5 seconds, plays it again with a pause in it, plays it quietly with a bell over it, and leaves. Its answer has the code that Discord shows for the call, so that you can compare the two. `/testall` leaves this one out |
| `/listentest` | Voice: the bot listens **to you alone** for 5 seconds after a bell, plays that back, and keeps nothing. By using it, you agree to that. Discord doesn't promise that bots can hear, so this may stop working |
| `/permissions` | What a member may do in the channel |
| `/status` | What the bot is doing, in the list of members |
| `/help` `/ping` `/events` | An embed, editing an answer, and which events came |
| `/echo` | Text, hidden answers. `@everyone` in it pings nobody |
| `/roll` `/color` `/options` | Every kind of option, choices, and an embed with all its parts |
| `/fruit` | Suggestions while you type |
| `/buttons` `/menus` `/form` | Buttons, all kinds of menus, and a form |
| `/layout` | Components V2: a message with every kind of block. Try its buttons, its menu of actions and its parts that open |
| `/survey` | Three forms, one after the other, with every kind of field: texts, choices, menus, a color and files |
| `/vote` | A collector: two buttons for 20 seconds, and who pressed which |
| `/cookie give` `/cookie count` | The framework: subcommands, and a cooldown that starts with the third use in 10 seconds |
| `/owner` | The framework: only the bot's owner gets a yes |
| `/slow` | Thinking, a late answer, and a message after it |
| `/file` | Files, with a picture in an embed |
| `/mention` | A ping that the message allows |
| `/dm` | A direct message. `!ping` works there too |
| `/info ...` | Servers, channels, roles and members, with subcommands and a group |
| `/raw` | An endpoint without a function of its own |
| `/purge` | Deleting many messages. You need the permission Manage Messages |
| `/role add` `/role remove` | Roles. Only for administrators, as are the next four |
| `/kick` `/ban` `/unban` | Moderation |
| `/stop` | Ends the bot. So does Ctrl-C in the terminal, which lets it finish what it does |
| Right click a user or a message, then **Apps** | `Show user` and `Quote message` |
| `!ping` `!react` `!help` | Plain messages |

The terminal shows each event as it comes: edit or delete a message, add a reaction, change a channel, or let somebody join. To see the bot reconnect, turn your network off for a minute.

`/servertest`, `/messagetest` and `/voicetest` need more permissions than earlier versions of this bot had. If the bot is in your server already, open the link in the terminal once more and accept.

## If something doesn't work

| What you see | What to do |
|---|---|
| `Discord doesn't accept the token` | Reset the token in the portal, and put the new one in `.env` |
| `Discord ended the connection for good` | Turn both intents on, as in step 1 |
| `Missing Permissions (50013)` for a role, a kick or a ban | In the server's settings, move the bot's role above the role or the member. Nobody can kick the server's owner |
| `Missing Permissions (50013)` in `/servertest` or `/messagetest` | Open the link in the terminal again, and accept the new permissions |
| `Discord doesn't let the bot into the voice channel` | The channel is full, or the bot lacks Connect there. Open the link in the terminal again |
| `The voice server doesn't answer over UDP` | A firewall blocks it. Voice needs UDP to the internet, and no open port |
| `Missing Access (50001)` | The bot can't see that channel |
| `the handlers are too slow` | Events came faster than the bot could handle them. [The guide](../../docs/GUIDE.md) says what to do about slow handlers |
| No commands | Read what the terminal says about your server. `GUILD_ID` has to be its id |

The bot starts as many shards as Discord wants, which is one for a small bot.
