//! A story told as a script: a line for each thing a person does or looks at. The player as
//! it is built plays it, so a story needs no build of its own, and prints each line with what
//! the editor was told by it, what it changed in the file, and where the focus went.
//!
//! A line is a command and what it takes, and `#` begins a comment. A place is `x,y` in points
//! of the window, or a text in quotes for the middle of the thing that shows exactly that
//! text, or nothing for where the cursor is. Before a text, `like` takes a part of what is
//! shown, and `field` or `label` one kind of thing alone; after it, `#2` takes the third such
//! thing. On the canvas, `card "id"` is the middle of the card of a node, `in "id" 1` and
//! `out "id" 0` are its ports counted from the top, and `chip "name"` is the middle of a
//! chip. An offset such as `+10,-4` may follow any place.

use std::iter::Peekable;
use std::path::Path;
use std::vec::IntoIter;
use std::{env, fs, process};

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::{Point, Rectangle, Size, Vector};
use iced_test::core::SmolStr;
use polaroid_edit::List;
use polaroid_gui::catalog::{CATEGORIES, OTHER, PORTS, category};
use polaroid_gui::theme::tile;
use polaroid_gui::{Command, Shown, sidebar};
use polaroid_iced::theme::font;
use polaroid_iced::theme::menu::{EDGE, GAP, LINE, MARK, SIDE, TEXT};
use polaroid_iced::width_of;
use polaroid_trust::User;
use serde_json::Value;

use super::gui::window::{Seen, Window};
use super::pictures::Pictures;

/// A word of a line, or a text in quotes.
#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Text(String),
}

/// What is left of a line.
type Tokens = Peekable<IntoIter<Token>>;

/// What a script last saw of the file and of the focus, so that only a change is printed.
struct Last {
    file: Value,
    focus: String,
}

/// Plays the script at `lines` on the pipeline file `file`, writes its pictures into `folder`,
/// and prints each line with what it led to. A line that cannot be done ends the script.
pub fn play(
    file: &Path,
    folder: &Path,
    lines: &Path,
) {
    let script = fs::read_to_string(lines).expect("the script is read");
    for path in [file, folder] {
        assert!(
            !is_kept(path),
            "{} lies in a checkout: play a copy of it elsewhere",
            path.display()
        );
    }
    let program = env::current_exe()
        .ok()
        .and_then(|program| {
            Some(
                program
                    .parent()?
                    .to_path_buf(),
            )
        });
    let user = User::new(
        env::var_os("POLAROID_USER_DIRECTORY"),
        env::home_dir(),
        program,
    );
    let mut story = Window::open(file, user, folder);
    let mut pictures = Pictures::new(folder);
    let mut last = Last {
        file: story.document(),
        focus: "none".to_owned(),
    };
    println!("[0] open {}", file.display());
    report(&mut story, &mut last);
    for (number, line) in script
        .lines()
        .enumerate()
    {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        println!("[{}] {line}", number + 1);
        let done = step(&mut story, &mut pictures, folder, line);
        report(&mut story, &mut last);
        if let Err(why) = done {
            println!("    STOPPED: {why}");
            let name = pictures.snap(&mut story, "stopped", None, 1.0);
            println!(
                "    picture: {}",
                folder
                    .join(name)
                    .display()
            );
            process::exit(2);
        }
    }
}

/// Prints what the editor was told since the last line, each place of the file that changed,
/// and where the focus is if it went elsewhere.
fn report(
    story: &mut Window,
    last: &mut Last,
) {
    // of the views that a turn of the wheel or a drag of the canvas goes through, the last
    let told = story.told();
    let is_view = |line: &String| line.starts_with("View(");
    for (nth, line) in told
        .iter()
        .enumerate()
    {
        let is_passed = is_view(line)
            && told
                .get(nth + 1)
                .is_some_and(is_view);
        if !is_passed {
            println!("    {}", cut(line, 700));
        }
    }
    let file = story.document();
    let mut changes = Vec::new();
    differences(&last.file, &file, "", &mut changes);
    for change in changes
        .iter()
        .take(16)
    {
        println!("    FILE {change}");
    }
    if changes.len() > 16 {
        println!("    FILE … and {} more places", changes.len() - 16);
    }
    last.file = file;
    let focused: Vec<String> = story
        .look()
        .iter()
        .filter(|seen| seen.is_focused)
        .map(listed)
        .collect();
    let focus = match &focused[..] {
        [] => "none".to_owned(),
        [field] => field.clone(),
        fields => format!("ON {} FIELDS AT ONCE: {}", fields.len(), fields.join("; ")),
    };
    if focus != last.focus {
        println!("    FOCUS {focus}");
        last.focus = focus;
    }
}

/// Notes each place where `after` differs from `before`: its JSON pointer, with what stood
/// there and what stands there now.
fn differences(
    before: &Value,
    after: &Value,
    at: &str,
    found: &mut Vec<String>,
) {
    let short = |value: &Value| cut(&value.to_string(), 220);
    match (before, after) {
        (Value::Object(was), Value::Object(is)) => {
            for (key, held) in was {
                match is.get(key) {
                    Some(holds) => differences(held, holds, &format!("{at}/{key}"), found),
                    None => found.push(format!("{at}/{key}: gone, was {}", short(held))),
                }
            }
            for (key, holds) in is {
                if !was.contains_key(key) {
                    found.push(format!("{at}/{key}: new, {}", short(holds)));
                }
            }
            let kept = |keys: &serde_json::Map<String, Value>, other: &serde_json::Map<_, _>| {
                keys.keys()
                    .filter(|key| other.contains_key(*key))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            if kept(was, is) != kept(is, was) {
                found.push(format!(
                    "{at}: its keys stand in another order, {:?}",
                    kept(is, was)
                ));
            }
        }
        (Value::Array(was), Value::Array(is)) if was.len() == is.len() => {
            for (nth, (held, holds)) in was
                .iter()
                .zip(is)
                .enumerate()
            {
                differences(held, holds, &format!("{at}/{nth}"), found);
            }
        }
        // a list of things with ids that grew or shrank: each is compared with its like
        (Value::Array(was), Value::Array(is)) if ids(was).is_some() && ids(is).is_some() => {
            let (before, after) = (ids(was).expect("checked"), ids(is).expect("checked"));
            for (nth, id) in before
                .iter()
                .enumerate()
            {
                match after
                    .iter()
                    .position(|other| other == id)
                {
                    Some(now) => {
                        differences(&was[nth], &is[now], &format!("{at}/{now}({id})"), found)
                    }
                    None => found.push(format!("{at}/{nth}({id}): gone, was {}", short(&was[nth]))),
                }
            }
            for (nth, id) in after
                .iter()
                .enumerate()
            {
                if !before.contains(id) {
                    found.push(format!("{at}/{nth}({id}): new, {}", short(&is[nth])));
                }
            }
            let kept = |ids: &[&str], other: &[&str]| {
                ids.iter()
                    .filter(|id| other.contains(id))
                    .map(|id| (*id).to_owned())
                    .collect::<Vec<_>>()
            };
            if kept(&before, &after) != kept(&after, &before) {
                found.push(format!(
                    "{at}: stands in another order, {:?}",
                    kept(&after, &before)
                ));
            }
        }
        // a list that grew or shrank: what it has in common at its ends is left out
        (Value::Array(was), Value::Array(is)) => {
            let least = was
                .len()
                .min(is.len());
            let first = was
                .iter()
                .zip(is)
                .take_while(|(held, holds)| held == holds)
                .count();
            let last = was
                .iter()
                .rev()
                .zip(is.iter().rev())
                .take(least - first)
                .take_while(|(held, holds)| held == holds)
                .count();
            for (nth, held) in was[first..was.len() - last]
                .iter()
                .enumerate()
            {
                found.push(format!("{at}/{}: gone, was {}", first + nth, short(held)));
            }
            for (nth, holds) in is[first..is.len() - last]
                .iter()
                .enumerate()
            {
                found.push(format!("{at}/{}: new, {}", first + nth, short(holds)));
            }
        }
        _ if before != after => found.push(format!("{at}: {} -> {}", short(before), short(after))),
        _ => {}
    }
}

/// Returns the id of each item of `list`, if each is an object with one and no two are alike.
fn ids(list: &[Value]) -> Option<Vec<&str>> {
    let ids: Vec<&str> = list
        .iter()
        .map(|item| {
            item.get("id")?
                .as_str()
        })
        .collect::<Option<_>>()?;
    let is_each_its_own = ids
        .iter()
        .enumerate()
        .all(|(nth, id)| !ids[..nth].contains(id));
    is_each_its_own.then_some(ids)
}

/// Does what `line` says, and returns why where it cannot be done.
fn step(
    story: &mut Window,
    pictures: &mut Pictures,
    folder: &Path,
    line: &str,
) -> Result<(), String> {
    let (command, rest) = line
        .split_once(char::is_whitespace)
        .unwrap_or((line, ""));
    let rest = rest.trim();
    let mut words = tokens(rest)?
        .into_iter()
        .peekable();
    match command {
        // what is typed is the rest of the line as it stands, or one text in quotes
        "type" => {
            let typed = match (words.next(), words.next()) {
                (Some(Token::Text(text)), None) => text,
                _ => rest.to_owned(),
            };
            story.typewrite(&typed);
            return Ok(());
        }
        "note" => return Ok(()),
        "shot" => {
            let scale = scale(&mut words).unwrap_or(1.0);
            let name = pictures.snap(story, &title(&mut words, "shot"), None, scale);
            println!(
                "    picture: {}",
                folder
                    .join(name)
                    .display()
            );
        }
        "crop" => {
            let bounds = rectangle(&mut words)?;
            let scale = scale(&mut words).unwrap_or(2.0);
            let name = pictures.snap(story, &title(&mut words, "crop"), Some(bounds), scale);
            println!(
                "    picture: {}",
                folder
                    .join(name)
                    .display()
            );
        }
        "look" => look(story, &mut words)?,
        "doc" => {
            let at = match words.next() {
                Some(Token::Word(at) | Token::Text(at)) => at,
                None => String::new(),
            };
            match story
                .document()
                .pointer(&at)
            {
                Some(value) => {
                    let text = serde_json::to_string_pretty(value).expect("JSON is written");
                    for line in cut(&text, 8000).lines() {
                        println!("    {line}");
                    }
                }
                None => println!("    the file has nothing at {at:?}"),
            }
        }
        "cards" => cards(story),
        "state" => state(story),
        "move" => {
            let to = place(story, &mut words)?;
            story.move_to(to);
        }
        "click" => {
            let at = place(story, &mut words)?;
            story.click(at);
        }
        "dclick" => {
            let at = place(story, &mut words)?;
            story.double_click(at);
        }
        "rclick" => {
            let at = place(story, &mut words)?;
            story.move_to(at);
            story.event_right(true);
            story.event_right(false);
        }
        "press" | "release" | "rpress" | "rrelease" => {
            if words
                .peek()
                .is_some()
            {
                let at = place(story, &mut words)?;
                story.move_to(at);
            }
            match command {
                "press" => story.button(true),
                "release" => story.button(false),
                "rpress" => story.event_right(true),
                _ => story.event_right(false),
            }
        }
        // the place it is let go at is looked for with the button held, as a person looks
        "drag" => {
            let from = place(story, &mut words)?;
            match words.next() {
                Some(Token::Word(word)) if word == "to" => {}
                _ => return Err("a drag is written `drag <place> to <place>`".to_owned()),
            }
            story.move_to(from);
            story.button(true);
            let to = place(story, &mut words)?;
            story.move_to(to);
            story.button(false);
        }
        "wheel" | "wheelx" => {
            let lines = number(&mut words, "how many lines the wheel turns")?;
            if words
                .peek()
                .is_some()
            {
                let at = place(story, &mut words)?;
                story.move_to(at);
            }
            match command {
                "wheel" => story.scroll(0.0, lines),
                _ => story.scroll(lines, 0.0),
            }
        }
        // the wheel is turned over the card until its lines are read, as a person does
        "zoom" => {
            let Some(Token::Text(id)) = words.next() else {
                return Err("`zoom` takes the id of a node in quotes".to_owned());
            };
            for _ in 0..40 {
                let at = canvas(story, "card", &id, 0)?;
                story.move_to(at);
                if story.zoom() >= 0.999 {
                    break;
                }
                story.wheel(1.0);
            }
            println!("    the canvas is zoomed to {:.2}", story.zoom());
        }
        "menu" => {
            let lists = menu(story);
            match rows(story, &lists) {
                Some((groups, _)) => {
                    for ((label, items), at) in lists
                        .iter()
                        .zip(groups)
                    {
                        let items: Vec<&str> = items
                            .iter()
                            .map(|(label, _)| label.as_str())
                            .collect();
                        println!("    {label:?} at ({:.0}, {:.0}): {items:?}", at.x, at.y);
                    }
                }
                None => println!("    no menu is open: a right press on the canvas opens it"),
            }
        }
        // a line of the menu is pressed by the cursor, by way of the group it stands in
        "pick" => {
            let (Some(Token::Text(group)), Some(Token::Text(item))) = (words.next(), words.next())
            else {
                return Err(
                    "`pick` takes a group of the menu and a line of it, each in quotes".to_owned(),
                );
            };
            let lists = menu(story);
            let offered = || {
                lists
                    .iter()
                    .map(|(label, items)| {
                        let items: Vec<&str> = items
                            .iter()
                            .map(|(label, _)| label.as_str())
                            .collect();
                        format!("{label:?}: {items:?}")
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            let found = lists
                .iter()
                .position(|(label, _)| *label == group)
                .and_then(|nth| {
                    let line = lists[nth]
                        .1
                        .iter()
                        .position(|(label, _)| *label == item)?;
                    Some((nth, line))
                });
            let Some((nth, line)) = found else {
                return Err(format!(
                    "the menu has no {item:?} under {group:?}. It offers {}",
                    offered()
                ));
            };
            let Some((groups, lines)) = rows(story, &lists) else {
                return Err("no menu is open: a right press on the canvas opens it".to_owned());
            };
            story.move_to(groups[nth]);
            story.button(true);
            story.button(false);
            // the way to a line goes across into the list of its group, then down it
            story.move_to(Point::new(lines[nth][0].x, groups[nth].y));
            story.move_to(lines[nth][line]);
            story.button(true);
            story.button(false);
        }
        "hold" => {
            let held = modifiers(&mut words)?;
            story.hold(held);
        }
        "key" => {
            let name = word(&mut words, "the name of a key")?;
            let (before, with) = (story.held(), modifiers(&mut words)?);
            let held = before | with;
            let is_typed = !(held.control() || held.alt() || held.logo());
            let (key, text) = match named(&name) {
                Some(Named::Space) => (Key::Named(Named::Space), Some(" ")),
                Some(named) => (Key::Named(named), None),
                None if name.chars().count() == 1 => {
                    (Key::Character(SmolStr::new(&name)), Some(name.as_str()))
                }
                None => {
                    return Err(format!(
                        "`{name}` is no key: a key is named as `Enter`, `Escape`, `ArrowLeft`, or \
                         is one character"
                    ));
                }
            };
            if !with.is_empty() {
                story.hold(held);
            }
            let text = text
                .filter(|_| is_typed)
                .map(SmolStr::new);
            story.key(key, text);
            if !with.is_empty() {
                story.hold(before);
            }
        }
        "pause" => story.pause(),
        "sleep" => {
            let ms = number(&mut words, "how many milliseconds")?;
            story.rest(ms as u32);
        }
        "load" | "named" => {
            let path = match words.next() {
                Some(Token::Word(word)) if word == "none" && command == "named" => None,
                Some(Token::Word(path) | Token::Text(path)) => Some(path),
                None => return Err(format!("`{command}` takes the path of a file")),
            };
            if let Some(path) = &path
                && is_kept(Path::new(path))
            {
                return Err(format!("{path} lies in a checkout: name a file elsewhere"));
            }
            let path = path
                .as_deref()
                .map(Path::new);
            match (command, path) {
                ("load", Some(path)) => story.load(path),
                (_, path) => story.named(path),
            }
        }
        "wait" => {
            if !story.waited() {
                println!("    the editor waits for nothing");
            }
        }
        "stepped" => {
            if !story.stepped() {
                println!("    no gallery plays");
            }
        }
        "late" => match word(&mut words, "`on` or `off`")?.as_str() {
            "on" => story.late(true),
            "off" => story.late(false),
            other => return Err(format!("`late` takes `on` or `off`, not `{other}`")),
        },
        "answer" => {
            let count = match words.peek() {
                Some(_) => number(&mut words, "how many questions are answered")? as usize,
                None => usize::MAX,
            };
            story.deliver(count);
            println!("    questions that still wait: {}", story.waiting());
        }
        "command" => {
            let name = title(&mut words, "");
            let plain = |text: &str| {
                text.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
                    .to_lowercase()
            };
            let command = Command::ALL
                .into_iter()
                .find(|command| {
                    plain(command.name()) == plain(&name)
                        || plain(&format!("{command:?}")) == plain(&name)
                });
            match command {
                Some(command) => story.command(command),
                None => {
                    let names: Vec<_> = Command::ALL
                        .into_iter()
                        .map(|command| format!("{command:?}"))
                        .collect();
                    return Err(format!(
                        "no command is called `{name}`: {}",
                        names.join(", ")
                    ));
                }
            }
        }
        "window" => {
            let wide = number(&mut words, "how wide the window is")?;
            let tall = number(&mut words, "how tall the window is")?;
            story.resize(Size::new(wide, tall));
        }
        "unfocus" => story.unfocus(),
        _ => return Err(format!("`{command}` is no command of a script")),
    }
    match words.next() {
        Some(Token::Word(left) | Token::Text(left)) => Err(format!(
            "the line was done, but `{left}` at its end was not understood"
        )),
        None => Ok(()),
    }
}

/// Prints what the window shows of what the tokens ask for: every text and field, those that
/// hold a part of a text, those in a part of the window, or those out of sight too.
fn look(
    story: &mut Window,
    words: &mut Tokens,
) -> Result<(), String> {
    let (mut part, mut within, mut is_all) = (None, None, false);
    while let Some(token) = words.next() {
        match token {
            Token::Text(text) => part = Some(text),
            Token::Word(word) if word == "all" => is_all = true,
            Token::Word(word) if word == "in" => within = Some(rectangle(words)?),
            Token::Word(word) => {
                return Err(format!(
                    "`look` takes a text in quotes, `all`, or `in x y w h`, not `{word}`"
                ));
            }
        }
    }
    let seen: Vec<Seen> = story
        .look()
        .into_iter()
        .filter(|seen| is_all || seen.is_shown)
        .filter(|seen| {
            part.as_ref()
                .is_none_or(|part: &String| {
                    seen.text
                        .contains(part.as_str())
                })
        })
        .filter(|seen| within.is_none_or(|within: Rectangle| within.intersects(&seen.bounds)))
        .collect();
    for seen in &seen {
        println!("    {}", listed(seen));
    }
    println!("    ({} listed)", seen.len());
    Ok(())
}

/// Prints the cards and the chips of the canvas that is shown, as the editor knows them.
fn cards(story: &mut Window) {
    let shown: Shown = story
        .editor()
        .shown()
        .clone();
    println!(
        "    canvas {:?}, {} cards, {} wires, selected {:?}",
        story
            .editor()
            .canvas(),
        shown.cards.len(),
        shown.wires.len(),
        story
            .editor()
            .selected()
    );
    for (key, card) in &shown.cards {
        let inputs: Vec<String> = card
            .inputs
            .iter()
            .map(|input| match &input.reads {
                Some(frame) => format!("{}<-{frame}", input.name),
                None => format!("{}<-nothing", input.name),
            })
            .collect();
        let outputs: Vec<String> = card
            .outputs
            .iter()
            .map(|output| {
                output
                    .frame
                    .to_string()
            })
            .collect();
        let flags = [
            (card.is_open, "open"),
            (card.is_stopped, "stopped"),
            (!card.is_enabled, "disabled"),
            (card.writes, "writes"),
            (card.table.is_some(), "table"),
            (
                card.gallery
                    .is_some(),
                "gallery",
            ),
            (card.sheet.is_some(), "sheet"),
            (card.opens.is_some(), "group"),
            (card.stack > 1, "stacked"),
        ]
        .into_iter()
        .filter_map(|(is_so, flag)| is_so.then_some(flag))
        .collect::<Vec<_>>()
        .join(" ");
        println!(
            "    {key:?} {} [{}] in the window at {} {:?}{} | {flags} | in [{}] out [{}]",
            card.id,
            card.block,
            bounds(story.onto(card.bounds)),
            card.status,
            card.wrong
                .as_ref()
                .map_or_else(String::new, |wrong| format!(" {:?}", cut(wrong, 300))),
            inputs.join(", "),
            outputs.join(", "),
        );
    }
    for (name, chip) in &shown.chips {
        println!(
            "    chip {} in the window at {} {:?}",
            name.as_str(),
            bounds(story.onto(chip.bounds)),
            cut(
                chip.held
                    .as_deref()
                    .unwrap_or_default(),
                200
            )
        );
    }
    if let Some(foot) = &shown.foot {
        println!("    foot {foot:?}");
    }
    println!("    the canvas is zoomed to {:.2}", story.zoom());
}

/// Returns where on the canvas the `kind` of the thing called `name` lies in the window: the
/// middle of a `card` or a `chip`, or the port `nth` from the top that a card takes `in` or
/// gives `out`.
fn canvas(
    story: &mut Window,
    kind: &str,
    name: &str,
    nth: usize,
) -> Result<Point, String> {
    let shown: Shown = story
        .editor()
        .shown()
        .clone();
    if kind == "chip" {
        let chip = shown
            .chips
            .iter()
            .find(|(chip, _)| chip.as_str() == name)
            .ok_or_else(|| format!("no chip called {name:?} lies on this canvas"))?;
        return Ok(story
            .onto(chip.1.bounds)
            .center());
    }
    let card = shown
        .cards
        .values()
        .find(|card| card.id.to_string() == name)
        .ok_or_else(|| format!("no card of a node {name:?} is on this canvas"))?;
    let ports = match kind {
        "in" => card.inputs.len(),
        "out" => card.outputs.len(),
        _ => {
            return Ok(story
                .onto(card.bounds)
                .center());
        }
    };
    if nth >= ports {
        return Err(format!(
            "the card of {name:?} has {ports} such ports, counted from 0"
        ));
    }
    // the ports of an edge are spread over the height of a tile, however tall the card is
    let down = tile::SIZE.height * (nth + 1) as f32 / (ports + 1) as f32;
    let across = match kind {
        "in" => 0.0,
        _ => card.bounds.width,
    };
    let port = Rectangle::new(
        Point::new(card.bounds.x + across, card.bounds.y + down),
        Size::new(0.0, 0.0),
    );
    Ok(story
        .onto(port)
        .position())
}

/// Returns the lists of the menu of the canvas as the editor makes them now: each group with
/// its lines, and what each line says at its end. The menu tells an operation nothing of its
/// lines, so they are made here as `canvas::menu::view` makes them.
fn menu(story: &Window) -> Vec<(String, Vec<(String, String)>)> {
    let editor = story.editor();
    let document = editor.document();
    let is_file = editor.shown().list == List::File;
    let (blocks, groups) = story.known();
    let line = |label: &str| (label.to_owned(), String::new());
    let commands = [
        (
            "Clipboard",
            [
                Command::Paste,
                Command::Copy,
                Command::Cut,
            ],
        ),
        (
            "Selection",
            [
                Command::Delete,
                Command::Group,
                Command::Ungroup,
            ],
        ),
    ]
    .map(|(label, commands)| {
        let taken = commands
            .into_iter()
            .filter(|command| editor.takes(*command))
            .map(|command| {
                (
                    command
                        .name()
                        .to_owned(),
                    command
                        .key()
                        .to_owned(),
                )
            });
        (label.to_owned(), taken.collect::<Vec<_>>())
    });
    let categories = CATEGORIES
        .iter()
        .map(|(category, listed)| {
            let known = listed
                .iter()
                .filter(|block| {
                    blocks
                        .iter()
                        .any(|known| known == **block)
                })
                .map(|block| line(block));
            ((*category).to_owned(), known.collect())
        });
    let other = blocks
        .iter()
        .filter(|name| category(name) == OTHER && !PORTS.contains(&name.as_str()))
        .map(|name| line(name));
    let ends = PORTS
        .into_iter()
        .filter(|_| !is_file)
        .map(line);
    let grouped = sidebar::List::Groups
        .shown(document)
        .into_iter()
        .map(|name| name.as_str())
        .chain(
            groups
                .iter()
                .map(String::as_str),
        )
        .flat_map(|name| {
            [
                line(name),
                line(&format!("{name} as a copy")),
            ]
        });
    let chips = |list: sidebar::List| {
        let names = list
            .shown(document)
            .into_iter()
            .filter(|_| is_file)
            .map(|name| line(name.as_str()));
        (
            list.title()
                .to_owned(),
            names.collect(),
        )
    };
    categories
        .chain([
            (OTHER.to_owned(), other.collect()),
            (
                sidebar::List::Groups
                    .title()
                    .to_owned(),
                ends.chain(grouped)
                    .collect(),
            ),
            chips(sidebar::List::Expressions),
            chips(sidebar::List::Functions),
            chips(sidebar::List::Values),
        ])
        .filter(|_| {
            editor
                .shown()
                .list
                .is_own()
        })
        .chain(commands)
        .filter(|(_, lines)| !lines.is_empty())
        .collect()
}

/// Returns where the middle of each group of the open menu lies in the window, and that of
/// each line of each group while that group is open, as `polaroid_iced::menu` lays `lists` out.
fn rows(
    story: &mut Window,
    lists: &[(String, Vec<(String, String)>)],
) -> Option<(Vec<Point>, Vec<Vec<Point>>)> {
    let at = story.menu()?;
    let room = Rectangle::with_size(story.size());
    let wide = |text: &str| width_of(text, TEXT, font::SANS);
    let widest = |widths: &mut dyn Iterator<Item = f32>| widths.fold(0.0, f32::max) + 2.0 * SIDE;
    let tall = |lines: usize| lines as f32 * LINE + 2.0 * EDGE;
    let within = |list: Rectangle| Rectangle {
        x: list
            .x
            .min(room.x + room.width - list.width)
            .max(room.x),
        y: list
            .y
            .min(room.y + room.height - list.height)
            .max(room.y),
        ..list
    };
    let middles = |list: Rectangle, lines: usize| {
        (0..lines)
            .map(|nth| {
                Point::new(
                    list.x + list.width / 2.0,
                    list.y + EDGE + LINE * (nth as f32 + 0.5),
                )
            })
            .collect::<Vec<_>>()
    };
    let width = widest(
        &mut lists
            .iter()
            .map(|(label, _)| wide(label)),
    ) + MARK;
    let list = within(Rectangle::new(at, Size::new(width, tall(lists.len()))));
    let lines = lists
        .iter()
        .enumerate()
        .map(|(nth, (_, lines))| {
            let width = widest(
                &mut lines
                    .iter()
                    .map(|(label, aside)| match aside.as_str() {
                        "" => wide(label),
                        aside => wide(label) + GAP + wide(aside),
                    }),
            );
            let x = match list.x + list.width + width <= room.x + room.width {
                true => list.x + list.width - 1.0,
                false => list.x - width + 1.0,
            };
            let beside = Rectangle::new(
                Point::new(x, list.y + nth as f32 * LINE),
                Size::new(width, tall(lines.len())),
            );
            middles(within(beside), lines.len())
        });
    Some((middles(list, lists.len()), lines.collect()))
}

/// Prints what the editor is in the middle of, and which commands it takes now.
fn state(story: &Window) {
    let editor = story.editor();
    let names = |commands: Vec<Command>| {
        commands
            .into_iter()
            .map(|command| format!("{command:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let window = story.size();
    println!("    title {:?}", editor.title());
    println!(
        "    canvas {:?}, selected {:?}",
        editor.canvas(),
        editor.selected()
    );
    println!(
        "    the file has a place: {}, output {:?}",
        editor.is_named(),
        editor.output()
    );
    println!("    waits {:?}", editor.waits());
    println!(
        "    plays {:?}",
        editor
            .steps()
            .map(|(frame, row)| format!("{frame} row {row}"))
    );
    println!(
        "    clipboard: {} entries, the chosen one is {}",
        editor
            .clipboard()
            .entries
            .len(),
        editor
            .clipboard()
            .chosen
    );
    println!(
        "    commands it takes now: {}",
        names(
            Command::ALL
                .into_iter()
                .filter(|command| editor.takes(*command))
                .collect()
        )
    );
    println!(
        "    on: {}",
        names(
            [
                Command::Names,
                Command::Help,
                Command::Scheme
            ]
            .into_iter()
            .filter(|command| editor.is_on(*command))
            .collect()
        )
    );
    println!("    foot {:?}", editor.shown().foot);
    println!("    shortcuts: {}", Command::keys().replace('\n', "; "));
    println!(
        "    questions that wait for the worker: {}",
        story.waiting()
    );
    println!("    window {:.0}x{:.0}", window.width, window.height);
}

/// Returns the words and the quoted texts of `line`. In a text, a backslash takes the next
/// character as it is, so `\"` is a quote.
fn tokens(line: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = line
        .chars()
        .peekable();
    while let Some(&next) = chars.peek() {
        if next.is_whitespace() {
            chars.next();
        } else if next == '"' {
            chars.next();
            let mut text = String::new();
            loop {
                match chars.next() {
                    Some('"') => break,
                    Some('\\') => text.push(
                        chars
                            .next()
                            .ok_or("a text ends in a backslash")?,
                    ),
                    Some(c) => text.push(c),
                    None => return Err("a text has no closing quote".to_owned()),
                }
            }
            tokens.push(Token::Text(text));
        } else {
            let mut word = String::new();
            while let Some(c) = chars.next_if(|c| !c.is_whitespace()) {
                word.push(c);
            }
            tokens.push(Token::Word(word));
        }
    }
    Ok(tokens)
}

/// Returns the place the next tokens name: where a text shows, a point of the window, or
/// where the cursor is, each moved by an offset that follows.
fn place(
    story: &mut Window,
    words: &mut Tokens,
) -> Result<Point, String> {
    let (mut kind, mut is_part) = (None, false);
    while let Some(Token::Word(word)) = words.peek() {
        match word.as_str() {
            "field" => kind = Some(true),
            "label" => kind = Some(false),
            "like" => is_part = true,
            _ => break,
        }
        words.next();
    }
    let on_canvas = words.next_if(|next| {
        matches!(next, Token::Word(word) if ["card", "in", "out", "chip"].contains(&word.as_str()))
    });
    if let Some(Token::Word(kind)) = on_canvas {
        let Some(Token::Text(name)) = words.next() else {
            return Err(format!(
                "`{kind}` takes the name of a thing on the canvas in quotes"
            ));
        };
        let nth = match words
            .next_if(|next| matches!(next, Token::Word(word) if word.parse::<usize>().is_ok()))
        {
            Some(Token::Word(nth)) => nth
                .parse()
                .expect("it was read as a number"),
            _ => 0,
        };
        let at = canvas(story, &kind, &name, nth)?;
        return Ok(at + offset(words)?);
    }
    let base = match words.peek() {
        Some(Token::Text(_)) => {
            let Some(Token::Text(text)) = words.next() else {
                unreachable!("a text was peeked");
            };
            let nth = match words
                .next_if(|next| matches!(next, Token::Word(word) if word.starts_with('#')))
            {
                Some(Token::Word(nth)) => nth[1..]
                    .parse::<usize>()
                    .map_err(|_| format!("`{nth}` is no number of a thing: write `#0`, `#1`"))?,
                _ => 0,
            };
            let seen = story.look();
            let matches = |seen: &&Seen| {
                kind.is_none_or(|is_field| is_field == seen.is_field)
                    && match is_part {
                        true => seen
                            .text
                            .contains(text.as_str()),
                        false => seen.text == text,
                    }
            };
            let found: Vec<&Seen> = seen
                .iter()
                .filter(matches)
                .collect();
            let shown: Vec<&&Seen> = found
                .iter()
                .filter(|seen| seen.is_shown)
                .collect();
            match shown.get(nth) {
                Some(seen) => seen.bounds.center(),
                None => {
                    let near: Vec<String> = seen
                        .iter()
                        .filter(|seen| {
                            seen.text
                                .to_lowercase()
                                .contains(&text.to_lowercase())
                        })
                        .take(12)
                        .map(listed)
                        .collect();
                    return Err(format!(
                        "nothing shows {text:?} (#{nth}): {} such are in sight, {} out of sight. \
                         What holds it as a part: [{}]",
                        shown.len(),
                        found.len() - shown.len(),
                        near.join("; ")
                    ));
                }
            }
        }
        Some(Token::Word(word)) if is_point(word) && !is_offset(word) => {
            let at = point(word)?;
            words.next();
            at
        }
        _ if kind.is_some() || is_part => {
            return Err("`field`, `label` and `like` stand before a text in quotes".to_owned());
        }
        _ => story.cursor(),
    };
    Ok(base + offset(words)?)
}

/// Returns the offset that the next token writes, or none where it writes none.
fn offset(words: &mut Tokens) -> Result<Vector, String> {
    let by = match words.next_if(|next| matches!(next, Token::Word(word) if is_offset(word))) {
        Some(Token::Word(by)) => point(&by)?,
        _ => Point::ORIGIN,
    };
    Ok(Vector::new(by.x, by.y))
}

/// Checks whether `word` is two numbers about a comma.
fn is_point(word: &str) -> bool {
    point(word).is_ok()
}

/// Checks whether `word` is an offset: two numbers about a comma, the first with its sign.
fn is_offset(word: &str) -> bool {
    word.starts_with(['+', '-']) && is_point(word)
}

/// Returns the two numbers that `word` writes about a comma.
fn point(word: &str) -> Result<Point, String> {
    let read = |part: &str| {
        part.parse::<f32>()
            .map_err(|_| format!("`{word}` is no place: write `x,y` or an offset `+x,-y`"))
    };
    let (x, y) = word
        .split_once(',')
        .ok_or_else(|| format!("`{word}` is no place: write `x,y` or an offset `+x,-y`"))?;
    Ok(Point::new(read(x)?, read(y)?))
}

/// Returns the next word, or says that `what` is missing.
fn word(
    words: &mut Tokens,
    what: &str,
) -> Result<String, String> {
    match words.next() {
        Some(Token::Word(word) | Token::Text(word)) => Ok(word),
        None => Err(format!("{what} is missing")),
    }
}

/// Returns the next word as a number, or says that `what` is missing.
fn number(
    words: &mut Tokens,
    what: &str,
) -> Result<f32, String> {
    let word = word(words, what)?;
    word.parse()
        .map_err(|_| format!("`{word}` is no number: {what} is one"))
}

/// Returns the part of the window that the next four numbers name: its left, its top, how
/// wide and how tall.
fn rectangle(words: &mut Tokens) -> Result<Rectangle, String> {
    let mut next = |what| number(words, what);
    let (x, y) = (next("the left of the part")?, next("the top of the part")?);
    let (wide, tall) = (next("how wide the part is")?, next("how tall the part is")?);
    Ok(Rectangle::new(Point::new(x, y), Size::new(wide, tall)))
}

/// Returns how many pixels a point is drawn with, where the next word says so as `2x`.
fn scale(words: &mut Tokens) -> Option<f32> {
    let scale = match words.peek() {
        Some(Token::Word(word)) => word
            .strip_suffix('x')?
            .parse()
            .ok()?,
        _ => return None,
    };
    words.next();
    Some(scale)
}

/// Returns the words that are left as one title, or `none` where none are left.
fn title(
    words: &mut Tokens,
    none: &str,
) -> String {
    let words: Vec<String> = words
        .map(|(Token::Word(word) | Token::Text(word))| word)
        .collect();
    match words.is_empty() {
        true => none.to_owned(),
        false => words.join(" "),
    }
}

/// Returns the modifier keys that the words left name; `none` names none.
fn modifiers(words: &mut Tokens) -> Result<Modifiers, String> {
    let mut held = Modifiers::empty();
    for Token::Word(word) | Token::Text(word) in words {
        held |= match word
            .to_lowercase()
            .as_str()
        {
            "ctrl" | "control" => Modifiers::CTRL,
            "shift" => Modifiers::SHIFT,
            "alt" => Modifiers::ALT,
            "logo" | "cmd" | "super" => Modifiers::LOGO,
            "none" => Modifiers::empty(),
            _ => {
                return Err(format!(
                    "`{word}` is no modifier key: ctrl, shift, alt, logo, none"
                ));
            }
        };
    }
    Ok(held)
}

/// Returns the key that has this `name`, if it is one of those with a name.
fn named(name: &str) -> Option<Named> {
    Some(match name {
        "Enter" => Named::Enter,
        "Escape" => Named::Escape,
        "Tab" => Named::Tab,
        "Space" => Named::Space,
        "Backspace" => Named::Backspace,
        "Delete" => Named::Delete,
        "Insert" => Named::Insert,
        "ArrowLeft" => Named::ArrowLeft,
        "ArrowRight" => Named::ArrowRight,
        "ArrowUp" => Named::ArrowUp,
        "ArrowDown" => Named::ArrowDown,
        "Home" => Named::Home,
        "End" => Named::End,
        "PageUp" => Named::PageUp,
        "PageDown" => Named::PageDown,
        "F1" => Named::F1,
        "F2" => Named::F2,
        "F5" => Named::F5,
        _ => return None,
    })
}

/// Returns a thing the window shows as a line: its kind, its text, where it is, and how.
fn listed(seen: &Seen) -> String {
    format!(
        "{} {:?} at {}{}{}",
        match seen.is_field {
            true => "field",
            false => "label",
        },
        seen.text,
        bounds(seen.bounds),
        match seen.is_focused {
            true => " FOCUSED",
            false => "",
        },
        match seen.is_shown {
            true => "",
            false => " (out of sight)",
        },
    )
}

/// Returns `bounds` as its corner and its size, in whole points.
fn bounds(bounds: Rectangle) -> String {
    format!(
        "({:.0}, {:.0}) {:.0}x{:.0}",
        bounds.x, bounds.y, bounds.width, bounds.height
    )
}

/// Returns `text`, or its first `most` characters with how many more it has.
fn cut(
    text: &str,
    most: usize,
) -> String {
    let count = text.chars().count();
    match count > most {
        true => {
            let first: String = text
                .chars()
                .take(most)
                .collect();
            format!("{first}… (+{} characters)", count - most)
        }
        false => text.to_owned(),
    }
}

/// Checks whether `path` lies in a checkout, whose files a story must not change.
fn is_kept(path: &Path) -> bool {
    let whole = path
        .canonicalize()
        .or_else(|_| {
            let parent = path
                .parent()
                .filter(|parent| {
                    !parent
                        .as_os_str()
                        .is_empty()
                })
                .unwrap_or(Path::new("."));
            parent.canonicalize()
        })
        .unwrap_or_else(|_| path.to_path_buf());
    whole
        .ancestors()
        .any(|above| {
            above
                .join(".git")
                .exists()
        })
}
