---
name: discord-bot
description: Plans and builds a Discord bot in Rattle with the discord.rt library. It interviews the user about everything first, in plan mode (every slash command, its options, who may use it, how it answers, events, saved data, voice), writes a plan for approval, and only then builds and tests the bot. Use it whenever the user wants to make, create, start or design a Discord bot, or wants to add or change commands in a bot made with discord.rt, even if they only say "make me a bot" or don't mention Rattle or a plan. Not for bots in another language or library that the user names, such as discord.js or discord.py.
argument-hint: "[what the bot is for]"
---

# Make a Discord bot

The user knows what they want the bot to do, but rarely says all of it at first. What nobody asked about is what comes out wrong later. So find out everything that a user of the bot could notice **before** any code exists, write it down, get a yes, and then build exactly that.

There are four steps: **ask, plan, build, hand over.** Don't write or change any file of the bot before the plan is approved.

**If a token is in the user's message**, say first that it isn't safe any more, as [below](#the-token).

Talk in the user's language, and simply. They may not be a programmer, so ask what the bot should *do*, and settle how the code does it yourself.

## 1. Ask

**Go into plan mode first.** Call `EnterPlanMode` unless plan mode is on already. If it isn't in your list of tools, load it with `ToolSearch` (`select:EnterPlanMode,ExitPlanMode,AskUserQuestion`). If there is no plan mode here, or the user declines it, do the same steps anyway: ask, show the plan in the chat, and wait for a yes.

Then start with the questions at once, with no long introduction. Read [references/interview.md](references/interview.md) now. It has the rounds, what to ask about each command, and what the library can't do. For a change to a bot that exists, use [the shorter way](#a-bot-that-exists-already).

How to ask:

- **Use `AskUserQuestion`**, with up to 4 questions in a call and 2 to 4 options in each. A `header` has 12 letters at most. The user can always type an answer of their own. Use `multiSelect` where several can be right, and `preview` to show what a message would look like. If the tool isn't there, ask in the chat, one round at a time.
- **Each question stands alone.** The user may see nothing but the question, so name the command: "Who may use `/warn`?", and not "Who may use it?".
- **Give real options for this bot**, with your recommendation first. "A yellow card with the reason and the number of warnings" helps, and "Embed" doesn't.
- **Go through the commands one by one**, and finish one before the next. If several are alike, ask once for all of them and name them all.
- **Don't ask what you know.** What the user has said already is an answer. Repeat it in the summary, not as a question.
- **Follow up.** If an answer opens something new ("they get a role" → which role, and who makes it?), ask that before you go on.
- **"You decide" is an answer.** Then choose something sensible, and mark it in the plan as your choice. If a whole round came back like that, ask once whether you should decide the small things for the rest too, such as texts, colors and limits. Still ask what each command does, who may use it, and what is kept.
- **Say at once what can't be done**, and offer what comes closest. A plan with something impossible in it wastes the user's time.

Meanwhile, check quietly what you can see yourself: whether the folder is free, whether Docker runs (`docker info`), and whether the compiler is there (`docker volume inspect rattle-toolchain` and `docker image inspect discord-rt-toolchain`). If something is missing, it becomes a step of the plan.

**You are done asking** when you could write down, for each command, what somebody types, what they see, what others see, and what happens when it goes wrong. Then read the whole list back in a few lines, and ask whether something is missing or wrong. Go on until the user says that it's complete.

## 2. Plan

Read the tables of [intents](references/building.md#intents) and [permissions](references/building.md#permissions) first, since the plan names both, and [structure.md](references/structure.md), which has the layout of the files. Sort the commands into topics for it. If you aren't sure that something can be built, look it up now, and not after the approval.

Write the plan in the file that plan mode names, with this structure, and with the headings in the user's language too. Leave out sections that don't apply.

```markdown
# <Name of the bot>
What it is for, in one or two sentences.

## Commands
### /name option:<type> [option:<type>]
- **Does:** ...
- **Who:** ...
- **Answer:** ... (who sees it, and an example of the text)
- **Goes wrong when:** ... → what the user sees
- **Limits:** ...

## Without a command
What the bot does by itself: when, where, and the exact text.

## What it remembers
What is kept, for how long, and who can delete it.

## At Discord
Switches in the developer portal, the bot's permissions with a reason for each, and channels or roles that the user has to make. If it changes or moderates members: the bot's role has to be above theirs.

## How it's built
The folder, the intents, the tests, and where it runs. Then the files as a tree, with a few words on what is in each.

## My choices
What the user left to me, or didn't say.

## Not included
What was asked for and isn't possible or wanted, and why.
```

Then call `ExitPlanMode`. That asks for the approval, so don't also ask in words. If the user wants changes, change the plan and ask again.

## 3. Build

Once it's approved:

1. **Make the project:** `"${CLAUDE_SKILL_DIR}/scripts/new_project.sh" FOLDER [NAME]`. It is in the folder of this skill. It copies a tested template and never overwrites anything. Start `./run.sh build` in the background right after that, since the first one takes some minutes. **On Windows,** the project has `run.bat` in place of `run.sh`, so use `.\run.bat` wherever this skill says `./run.sh`, also in what you tell the user. The script that makes the project needs Bash, and the one of Git for Windows is enough.
2. **Read** [references/building.md](references/building.md) before you write any code. Rattle looks like Rust and isn't, and that file says what differs, where the documentation is, and how to look up a function.
3. **Write the bot in the files that the plan names,** one topic after another, as [structure.md](references/structure.md) says. Take the tested pieces where they fit: [recipes.md](references/recipes.md) has saved data, random numbers, clocks, buttons, menus, commands with parts, welcome messages and other languages, [moderating.md](references/moderating.md) has timeouts, private messages, roles and filters, and [music.md](references/music.md) plays files. The template's `/ping` and `/help` are examples, so take them out if the plan doesn't have them, also `commands/ping.rt` and `tests/ping.rt`.
4. **Write a test for each command** in `src/tests/`, in a file with the name of its topic, also for who may not use it and for what goes wrong. The pretend Discord needs no token.
5. **Run** `./run.sh test`, and fix the code until it passes. Then run `./run.sh build`.
6. **Compare the code with the plan**, line by line, and the files with its tree. Bring the table of files in the bot's `README.md` up to date. If something has to differ, tell the user and don't hide it.

## 4. Hand over

Tell the user, in order and briefly:

1. How to make the bot at Discord: the [developer portal](https://discord.com/developers/applications), **New Application**, and on the page **Bot** press **Reset Token**. Name the switches there that this bot needs, or say that it needs none.
2. The link that adds the bot to a server, with the permissions from the plan. The user fills in the application's id: `https://discord.com/oauth2/authorize?client_id=APPLICATION_ID&scope=bot+applications.commands&permissions=NUMBER`. [references/building.md](references/building.md#permissions) has the numbers.
3. Where the token goes: in `.env`, right after `DISCORD_TOKEN=`, with no quotes and no spaces.
4. What they have to make in their server: channels, roles, and the bot's role above those that it changes.
5. How to start it: `./run.sh`. The bot is only online while that runs, and Ctrl-C stops it. If it should always be on, [server.md](references/server.md) has the steps.
6. Where the code of each topic is, in a line or two, what the tests showed, what only the real Discord can show, and what is different from the plan.

## A bot that exists already

For a new command or a change, don't go through the whole interview:

1. Go into plan mode, and read the bot's code and its tests.
2. Ask only about what is new: [round 3](references/interview.md#round-3-each-command) for each new command, in two or three calls. Don't ask about the name, the folder, the language or where it runs. What the bot does already shows how it answers, so follow that.
3. The plan has the new commands as above, and then two more sections: **What changes**, with each file and what happens in it, and **What stays as it is**.
4. Build it in the bot's own structure, also if [ours](references/structure.md#a-bot-with-another-layout) is another, with tests for what is new. All old tests have to pass too.

## The token

Whoever has the token controls the bot. So never ask for it in the chat, never open or print `.env`, and never put the token in the code. If the user pastes it anyway, don't repeat it, and tell them to press **Reset Token** and to write the new one in `.env` themselves.

Starting the bot connects it to the real Discord, where others see it. Leave that to the user. If they ask you to start it, do that once the token is in `.env`: `run.sh` says so if it isn't.
