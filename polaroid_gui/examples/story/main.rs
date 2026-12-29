//! The story player: the script of what a person does is played in a window without a screen,
//! and each line is printed with what it led to. `story script <pipeline file> <folder> <script>`
//! plays a script on a pipeline file and writes its pictures into the folder; `script.rs` says
//! what a line of a script may be. The plugin `utils` is found beside the player, in
//! `plugins/utils/`.

mod pictures;
mod script;

use std::env;
use std::path::Path;

/// The window without a screen, read from the handbook's tests.
#[path = "../../../docs_polaroid/gui"]
mod gui {
    pub mod window;
}

/// How the player is called.
const USAGE: &str = "usage: story script <pipeline file> <folder> <script>";

fn main() {
    let args: Vec<String> = env::args()
        .skip(1)
        .collect();
    let [mode, file, folder, lines] = args.as_slice() else {
        panic!("{USAGE}");
    };
    assert_eq!(mode, "script", "{USAGE}");
    script::play(Path::new(file), Path::new(folder), Path::new(lines));
}
