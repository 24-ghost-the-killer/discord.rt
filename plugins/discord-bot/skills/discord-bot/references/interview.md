# The interview

Contents: [Round 1: the bot](#round-1-the-bot) · [Round 2: the list of commands](#round-2-the-list-of-commands) · [Round 3: each command](#round-3-each-command) · [Round 4: without a command](#round-4-without-a-command) · [Round 5: the rest](#round-5-the-rest) · [Round 6: the summary](#round-6-the-summary) · [What can't be done](#what-cant-be-done) · [An example](#an-example)

The rounds are a checklist and not a script. Skip what is answered, and what can't matter for this bot. A bot with two small commands needs a few questions, and one for moderating a big server needs many. Aim for 8 rounds or fewer, also for a big bot: put alike commands together, and leave out what has one sensible answer. That goes under "My choices" in the plan, where the user can still change it.

**Offer the choice early.** Once the list of commands is there, ask how thorough the user wants it: every detail, or only what matters, while you decide texts, colors and limits. With "every detail", take as many rounds as it needs and leave nothing out.

For a change to a bot that exists, read its code first. Then only ask about what is new or changes.

## Round 1: the bot

- **What is it for?** Moderating, fun and games, help and information, music, a community's routines, something else. More than one can be right.
- **Which server is it for?** One of the user's, or many. With many, everything that somebody can set has to be kept for each server.
- **When should it be online?** Only while they start it, always on this computer, or always on a server? This decides a lot: polls, reminders and filters do nothing while the bot is off. A server has to be x86-64 Linux, so write in that option that a Raspberry Pi and other ARM machines don't work, and [server.md](server.md) says how it works there.
- **Which language does it speak**, and how does it sound: friendly, short, funny?

And in the next call, if it isn't clear yet: **its name and the folder** for the project. Suggest both. The project's name has small letters, numbers and `_`, starts with a letter, and isn't `bot`.

## Round 2: the list of commands

Suggest commands that fit what the bot is for, as a question where several can be chosen, and say that the user can type their own. Only four fit in one question, so use two or three questions for groups. Then ask which others it should have, with a few more ideas and "No, that's all" as options, until that is the answer.

Settle for each its **name** (small letters, no spaces) and **what it does in one sentence**. Commands that belong together can be one command with parts, such as `/warn add` and `/warn list`. Ask whether they want that if there are three or more. A command with parts can't be used alone: with `/warn add`, there is no plain `/warn`.

## Round 3: each command

For each command, find out all of this:

| What | Ask |
|---|---|
| **Does** | What exactly happens, step by step? Is there more than one way it can go? |
| **Options** | What does the user fill in? For each: a text, a number, a member, a role, a channel, a file, yes or no, or one of a fixed list. Must it be filled in? What if it is left out? The least and the most? Should Discord suggest values while they type? |
| **Who** | Everybody, those with a permission, those with a role, or only the owner? A permission is better than a role, since Discord then hides the command from others. A role works too, and [moderating.md](moderating.md#who-may-do-it-to-whom) has the check. Also in direct messages, or only in a server? |
| **Seen by** | Everybody in the channel, or only the one who used it? |
| **Looks** | A plain text, a card with a color and fields, or blocks with pictures? Which words? Show an example with a `preview` if you can. |
| **Goes on** | Buttons, a menu or a form? What does each do, who may press it, and for how long? |
| **Remembers** | Does it keep something? For how long, and who can see or delete it? |
| **Goes wrong** | What can fail, and what does the user see then? |
| **Limits** | How often may one person use it? |

A small command needs one or two calls of `AskUserQuestion`, and one with several parts or steps three: first what it does with which options, then who, seen by and looks, and then what goes wrong and limits. If many commands look alike, ask about their looks, errors and limits once for all.

Some commands need questions of their own:

- **Kick, ban, timeout, warn:** Is a reason needed? Does the member get a message first? Is it written in a log channel? What happens after a number of warnings, and at the one after that? Do warnings end? Can members see their own? Does removing take one away, or all? May a moderator do it to somebody with a higher role? (Recommend no.)
- **Deleting messages:** How many at most? Only of one member? Discord only deletes messages of the last 14 days together.
- **Roles:** Which roles exactly? One or several at once? Does pressing again take it away? The bot's own role has to be above them.
- **Tickets:** Who sees them? A channel or a thread? Who closes them, and what is kept?
- **Polls:** Discord's own polls, or buttons? Discord's own have up to 10 answers of 55 letters and run for 1 hour to 32 days, people can change their vote, everybody sees who voted for what, and they go on while the bot is off. With buttons, the bot can keep votes secret, and has to be online.
- **Points and levels:** For what does one get them, how many, and how is cheating stopped? Is there a list of the best?
- **Reminders and giveaways:** The longest time? Who can stop one? Who can win, and how often?
- **Music:** Say first [what can't be done](#what-cant-be-done). Then: who puts the files there? Does a second song wait, or replace the first? Who may skip and stop: everybody in the call, or the one who asked for it? When does the bot leave? Which of pause, volume and a list do they want?

## Round 4: without a command

Ask whether the bot should do something by itself. For each: in which channel, with which text, and when not.

- Greet new members, say goodbye, or give new members a role
- React to words or answer questions in messages
- Write in a log channel what was deleted or changed, and who joined and left
- Give roles for a reaction or a button
- Write something at fixed times. Which day and hour, and in which country's time?
- Warn or delete at bad words, links or spam. Who is excepted, does an edited message count too, and do invitations to one's own server count?

Three of these need a switch in the developer portal, so say so in the question: seeing members come and go (**Server Members Intent**), reading what people write (**Message Content Intent**), and seeing who is online (**Presence Intent**). A bot in 100 servers or more needs Discord's permission for them.

## Round 5: the rest

- **Settings:** Should admins be able to change something with a command, such as the welcome channel? Or is it fixed?
- **Data:** What of all this must still be there after a restart? Should somebody be able to delete what is kept about them? If something is kept for each member: is it deleted when they leave the server? That needs the **Server Members Intent**, and the bot doesn't see those who leave while it is off.
- **Its look:** The color of its cards, and a status such as "Playing chess".
- **`/help`:** The library can make one with all commands. (Recommend yes.)
- **At Discord:** Is there a bot in the developer portal already, and a server for tests? If its token was used by another program, the new bot replaces that program's commands. Don't ask for the token itself.

## Round 6: the summary

Read back every command in one line, what happens without a command, and your own choices. Then ask, with `AskUserQuestion`: is it complete, or is something missing or wrong?

## What can't be done

Say this as soon as it comes up:

| Wish | The answer |
|---|---|
| Music from YouTube, Spotify or another service | No. The bot plays MP3 and Opus files that are in its folder |
| Data from another website, such as the weather, prices, or an AI | The library only talks to Discord, and has nothing ready for others. It would be work of its own with an uncertain end, so leave it out unless the user insists |
| A database | There is no client for one. The bot keeps its data in a file, which is enough for some servers |
| Every text in the user's language | Yes. The library's own texts are English, and [a small piece](recipes.md#another-language) translates them. `/help` keeps its name |
| Acting as a user's own account | Never. Discord forbids it |
| Seeing or recording screens in a call | No |
| Recording voices | The bot can hear users who agreed to it, and nobody else. It is new, and Discord doesn't promise that it goes on working |
| Music or anything else in a call | Yes, but say this before they decide: voice is new and was only tried in short calls, and no expert has reviewed its encryption |
| Calls that have to stay secret | Don't bring the bot in. No expert has reviewed its encryption |
| Seeing messages from before the bot joined, or what was deleted while it was off | It can read old messages of a channel if it may, but nothing that was deleted before it saw it |
| Messages to every member | Don't. Discord treats that as spam and blocks the bot |
| Running on Windows, or a server or Raspberry Pi with ARM | The bot is a program for x86-64 Linux. Docker Desktop runs it on a Mac and on Windows, where it is new and barely tested. Servers with ARM don't work |

If you aren't sure whether something works, look it up before you promise it: https://github.com/24-ghost-the-killer/discord.rt/tree/v2.1.2/docs. `API.md`, `COMPONENTS.md` and `VOICE.md` have the most.

## An example

The user said: "a bot for my gaming server with warnings". For `/warn`, the first call could be:

1. **"What does a moderator fill in for `/warn`?"** The member and a reason that is needed (recommended) · The member, and a reason if they want · The member, a reason and how bad it is
2. **"What happens when a member gets their 3rd warning with `/warn`?"** Nothing, moderators decide (recommended) · A timeout of 1 hour · They are kicked
3. **"Does the member get a direct message from `/warn`?"** Yes, with the reason and the number of warnings (recommended) · No, only the moderators know
4. **"How long does a warning from `/warn` count?"** Until a moderator removes it (recommended) · 30 days · 90 days

And the second:

1. **"Who may use `/warn`?"** Those who may time out members (recommended) · Only admins · Those with a role that you name
2. **"Who sees the answer of `/warn`?"** Only the moderator (recommended) · Everybody in the channel
3. **"Should `/warn` also write in a log channel?"** Yes, in one that admins choose with a command · Yes, in a channel with a fixed name · No

The answers open two more: a command to see warnings, and one to remove them.
