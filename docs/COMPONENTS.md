# Components V2

A message can be made of blocks instead of a text and embeds. Discord calls this Components V2, and the library turns it on by itself as soon as a message has a block.

```rattle
use discord_rt::{
    Block, Button, ButtonStyle, CollapsibleItem, Container, Error, Media, NewMessage, Rest, Section, ThumbnailSize,
};

fn welcome(rest: &Rest, channel_id: u64, picture: Vec<u8>) -> Result<(), Error> {
    let person = Section::with_thumbnail("## Welcome, Ann", Media::file("ann.png"), ThumbnailSize::Medium)
        .text("Good to have you here.");
    let start = Section::with_button("Ready?", Button::new(ButtonStyle::Success, "start", "Start"));
    let card = Container::new()
        .color(0x57f287)
        .block(Block::section(person))
        .block(Block::line())
        .block(Block::section(start));
    let message = NewMessage::new()
        .container(card)
        .collapsible(vec![CollapsibleItem::new("Rules", vec![Block::text("Be kind.")])])
        .file("ann.png", picture);
    rest.send_message(channel_id, &message)?;
    Ok(())
}
```

## The blocks

| Block | What it shows |
|---|---|
| `Block::text` | Text with Discord's formatting |
| `Block::section` | Up to three texts with a button, a picture or an overflow menu beside them |
| `Block::gallery` | 1 to 10 pictures or videos |
| `Block::file` | A file |
| `Block::line`, `Block::separator` | A line, or space |
| `Block::row` | Up to five buttons and overflow menus, or one menu to select from |
| `NewMessage::container` | A box with a color, which holds any of the above |
| `NewMessage::collapsible`, `Container::collapsible` | Parts that users open and close |

An `OverflowMenu` is a button that opens a list of actions. An action's id comes back as `interaction.name`, just as a button's does.

## What to know

- A message with blocks can't also have a text, embeds or rows. The library refuses to send one. `Block::text` and `Block::row` take their place.
- A message can have 40 components, counting those inside others, and 4000 characters in all its texts together. The library checks both before it sends, as it does the lengths of labels, ids and the rest.
- A file only shows if `Block::file`, `Media::file` or a thumbnail names it.
- An edit with blocks replaces all of the old message, and also turns an ordinary message into one with blocks. **Discord allows no way back.**
- Mentions in blocks ping nobody unless the message allows it, as in any other message.
- To answer late, send `Reply::Later` first and the blocks with `Rest::edit_answer`.

## Forms

```rattle
use discord_rt::{Choice, Error, Field, Interaction, Modal, Reply, Rest, Select, TextInput};

fn ask(rest: &Rest, interaction: &Interaction) -> Result<(), Error> {
    let teams = vec![Choice::new("red", "Red"), Choice::new("blue", "Blue").description("Needs players")];
    let form = Modal::new("signup", "Sign up")
        .text("We only use this for the tournament.")
        .input(TextInput::line("name", "Your name").length(1, 50))
        .field(Field::choose_one("team", "Team", teams))
        .field(Field::select("Who comes with you?", Select::users("friends").between(0, 3)).optional())
        .field(Field::files_of("photo", "A photo", &["image"]).optional());
    rest.answer(interaction, &Reply::Modal(form))
}

fn read(interaction: &Interaction) {
    let name = interaction.input("name").unwrap_or("");
    let team = interaction.input("team").unwrap_or("");
    let friends = interaction.field("friends").items().len();
    println!("{name} joins {team} with {friends} friends and {} photos.", interaction.files("photo").len());
}
```

| Field | What comes back |
|---|---|
| `TextInput` | `interaction.input(id)` |
| `Field::choose_one` | `interaction.input(id)`, or `None` |
| `Field::choose_many`, `Field::select` | `interaction.field(id).items()`, a list |
| `Field::checkbox` | `interaction.field(id).as_bool()` |
| `Field::color` | `interaction.field(id).as_u64()`, or `None` |
| `Field::files`, `Field::files_of` | `interaction.files(id)` |

A form holds 1 to 5 parts, and each `text` counts as one. The library refuses more before it asks Discord. Discord doesn't open a form as the answer to another form, so for more fields, answer with a button that opens the next one. `/survey` in [the example bot](../examples/bot/src/blocks.rt) does that.

Fields have to be filled in unless they are `optional()`. One that allows none with `between(0, ..)` has to be optional too, or Discord refuses the form. `Field::files_of` only looks at the names of files, so don't trust that a picture is one.
