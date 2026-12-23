// The handbook's pictures, and helpers that show parts of files read from the files themselves.
#import "lib.typ": *
#import "@preview/fletcher:0.5.8": diagram, edge, node

// The state of each piece; a piece not listed is planned.
#let state = (
  polaroid: "built",
  polaroid_core: "built",
  polaroid_run: "built",
  polaroid_builtins: "built",
  polaroid_utils: "built",
  polaroid_plugin: "built",
  polaroid_library: "built",
  polaroid_trust: "built",
  polaroid_plot: "built",
  polaroid_session: "built",
  sessions: "built",
  child: "built",
  polaroid_work: "built",
  polaroid_edit: "built",
  polaroid_form: "built",
  polaroid_chain: "built",
  polaroid_history: "built",
  polaroid_iced: "built",
  polaroid_gui: "built",
  id: "built",
  fault: "built",
  document: "built",
  schema: "built",
  kernels: "built",
  names: "built",
  block: "built",
  registry: "built",
  pipeline: "built",
  check: "built",
  "check/file": "built",
  "check/unfold": "built",
  "check/graph": "built",
  "check/read": "built",
  "check/targets": "built",
  "check/columns": "built",
  "pipeline/plan": "built",
  "pipeline/walk": "built",
  "polaroid/cli": "built",
  methods: "built",
)

// The stroke, fill and text colour of each state a piece can be in.
#let looks = (
  built: (0.8pt + accent, accent.lighten(86%), ink),
  planned: ((paint: faint, thickness: 0.6pt, dash: "dashed"), white, faint),
)

// Returns the stroke, fill and text colour for a piece's state.
#let look(key) = looks.at(state.at(key, default: "planned"))

// Draws a box in the look of a piece's state, or of the state `now` if one is given.
#let chip(key, body, width: auto, inset: (x: 5pt, y: 4pt), now: none) = {
  let (stroke, fill, colour) = if now == none { look(key) } else { looks.at(now) }
  box(width: width, inset: inset, radius: 3pt, stroke: stroke, fill: fill, text(fill: colour, body))
}

// Draws a diagram node in the look of a piece's state.
#let piece(pos, key, body, ..args) = {
  let (stroke, fill, colour) = look(key)
  node(pos, text(fill: colour, body), stroke: stroke, fill: fill, corner-radius: 3pt, inset: 5pt, ..args)
}

// Sets a name above a short description, as the boxes in a picture show them.
#let named(name, what) = {
  set par(justify: false, leading: 0.45em)
  text(size: 8pt, weight: "bold", name)
  if what != none { linebreak(); text(size: 7pt, what) }
}

// Draws a small empty box in a piece's look, or in the look of the state `now`.
#let swatch(key, now: none) = box(chip(key, h(5mm), inset: (y: 3pt), now: now))

// The key to the states, shown under a picture.
#let legend = {
  set text(size: 7pt)
  let entry(now, words) = swatch(none, now: now) + h(3pt) + text(fill: faint, words)
  align(center, stack(dir: ltr, spacing: 12pt,
    entry("built", [built]),
    entry("planned", [planned]),
  ))
}

// Shows a picture with the key to the states under it.
#let figured(body) = block(width: 100%, breakable: false, above: 1.2em, below: 1.4em, {
  align(center, body)
  v(6pt)
  legend
})

// Draws a diagram in the handbook's style: thin edges, small labels.
#let drawing(..args) = diagram(
  node-shape: rect,
  node-stroke: 0.6pt + faint,
  edge-stroke: 0.6pt + faint,
  label-size: 7pt,
  mark-scale: 70%,
  ..args,
)

// The crates, and what each uses besides the core, which nearly all of them use; an arrow is left
// out where the crate it would point at is reached along another already.
#let crates = drawing(
  spacing: (4mm, 8mm),
  piece((3, 0), "polaroid", named(`polaroid`, [the command line and \ the editor, one program]), name: <bin>),
  piece((0, 1), "polaroid_history", named(`polaroid_history`, [checkpoints of \ a pipeline file]), name: <history>),
  piece((2, 1), "polaroid_gui", named(`polaroid_gui`, [the editor: window, \ canvas, cards]), name: <gui>),
  piece((4, 1), "polaroid_plot", named(`polaroid_plot`, [the block `plot`, over \ Zink's plot spec]), name: <plot>),
  piece((0, 2), "polaroid_chain", named(`polaroid_chain`, [an expression \ as its calls]), name: <chain>),
  piece((1, 2), "polaroid_iced", named(`polaroid_iced`, [widgets of iced: \ theme, board, table]), name: <iced>),
  piece((2, 2), "polaroid_edit", named(`polaroid_edit`, [edits of \ a document]), name: <edit>),
  piece((3, 2), "polaroid_form", named(`polaroid_form`, [a form as data, \ from a schema]), name: <form>),
  piece((4, 2), "polaroid_work", named(`polaroid_work`, [a worker of a window, \ in a child process]), name: <work>),
  piece((0, 3), "polaroid_builtins", named(`polaroid_builtins`, [the built-in blocks \ and methods]), name: <blocks>),
  piece((2, 3), "polaroid_utils", named(`polaroid_utils`, [kernels over list \ columns, for Polars]), name: <utils>),
  piece((3, 3), "polaroid_library", named(`polaroid_library`, [finds plugins, decides \ which load, calls kernels]), name: <library>),
  piece((4, 3), "polaroid_session", named(`polaroid_session`, [kept frames \ between edits]), name: <session>),
  piece((2, 4), "polaroid_plugin", named(`polaroid_plugin`, [`Kernel`, `Library`, and \ the boundary Polars \ calls them through]), name: <plugin>),
  piece((3, 4), "polaroid_trust", named(`polaroid_trust`, [the user directory, \ plugins directories, \ the libraries allowed]), name: <trust>),
  piece((4, 4), "polaroid_run", named(`polaroid_run`, [running: the output \ directory, kept frames]), name: <runner>),
  // the words are placed, so their width does not push the columns apart
  piece((2, 5), "polaroid_core", block(width: 20mm, height: 9mm, place(center + horizon, box(width: 120mm,
    named(`polaroid_core`, [`check(document, registry, kernels, pipeline_directory)`; every crate
    above uses it \ but `polaroid_iced`, `polaroid_trust`, `polaroid_plugin` and
    `polaroid_utils`])))),
    enclose: ((0, 5), (4, 5)), name: <core>),
  edge(<bin>, <gui>, "-|>"),
  edge(<bin>, <plot>, "-|>"),
  edge(<gui>, <history>, "-|>"),
  edge(<gui>, <iced>, "-|>"),
  edge(<gui>, <edit>, "-|>"),
  edge(<gui>, <form>, "-|>"),
  edge(<gui>, <chain>, "-|>"),
  edge(<gui>, <work>, "-|>"),
  edge(<chain>, <blocks>, "-|>"),
  edge(<work>, <session>, "-|>"),
  edge(<work>, <library>, "-|>"),
  edge(<session>, <runner>, "-|>"),
  edge(<library>, <trust>, "-|>"),
  edge(<library>, <plugin>, "-|>"),
  edge(<utils>, <plugin>, "-|>"),
)

// The modules of the core in order; each uses only those above it.
#let core-line = (
  (key: "id", says: [`NodeId`, `FrameId`, `Name`, and the rules of an id]),
  (key: "fault", says: [`Fault`, `Stage`, `Refusal`, `Pointer`; a panic caught as a fault]),
  (key: "document", says: [`Document`, `Node`, `Group`: the file, field for field; load, save]),
  (key: "schema", says: [walking a JSON schema; Polars' schema of an expression]),
  (key: "kernels", says: [`Kernels`: kernels by name, each the schema of its kwargs and a call]),
  (key: "names", says: [the meaning of `$expr`, `$value`, `$arg` and `$kernel`, and where each is put]),
  (key: "block", says: [`Block`, `Input`; `Sink`; `Write`]),
  (key: "registry", says: [`Registry`: blocks by name, one erased type, their schemas]),
  (key: "pipeline", says: [`Pipeline` as a type: what `check` gives]),
  (key: "check", says: [`check`: file, unfold, read, graph, targets, columns]),
  (key: "pipeline/plan", says: [the columns `check` found; the real plans, built when asked, also from kept rows; the writes]),
  (key: "pipeline/walk", says: [what is up stream and down stream of nodes; the levels of kept frames]),
)

// The modules as a column of boxes, top first, each with an arrow up to what it may use.
#let module-line = {
  set par(justify: false)
  let arrow = text(size: 8pt, fill: faint, sym.arrow.t)
  grid(
    columns: (32mm, 1fr),
    column-gutter: 8pt,
    align: (center + horizon, left + horizon),
    ..core-line.enumerate().map(((i, m)) => (
      ..if i > 0 { (grid.cell(inset: (y: 2pt), arrow), []) },
      chip(m.key, text(size: 8pt, weight: "bold", raw(m.key)), width: 100%),
      text(size: 8pt, m.says),
    )).flatten()
  )
}

// Draws one mark in the table of concerns: the piece's look, or a `?` if it is not decided.
#let mark(key) = if state.at(key, default: "planned") == "open" { text(size: 8pt, weight: "bold", fill: faint)[?] } else { swatch(key) }

// The crates as the table of concerns lists them, left to right.
#let crate-columns = (
  ("polaroid_core", "core"), ("polaroid_builtins", "builtins"), ("polaroid_run", "run"), ("polaroid_plot", "plot"),
  ("polaroid_session", "session"), ("polaroid_work", "work"), ("polaroid_edit", "edit"),
  ("polaroid_history", "history"), ("polaroid_iced", "iced"),
  ("polaroid_gui", "gui"),
  ("polaroid", "polaroid"),
)

// Draws the table of concerns: each concern, the crates that own it, and its piece's state.
#let concerns(rows) = {
  set par(justify: false)
  set text(size: 8pt)
  table(
    columns: (1fr,) + (12mm,) * crate-columns.len(),
    align: (left + horizon,) + (center + horizon,) * crate-columns.len(),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 3pt, y: 4pt),
    table.header([], ..crate-columns.map(((key, short)) => text(size: 7pt, weight: "bold", fill: look(key).at(2), short))),
    ..rows.map(((what, crates, key)) => (what, ..crate-columns.map(((c, _)) => if c in crates { mark(key) } else { [] }))).flatten(),
  )
}

// Returns the first line a file says about itself: its first comment, or else its first heading.
#let first-line(path) = {
  let found = read(path).split("\n").find(l => l.starts-with("//") or l.starts-with("= "))
  assert(found != none, message: path + " says nothing of itself: give it a first `//!` line")
  found.replace(regex("^(//!?|=)\s*"), "").replace(regex("\s*<[\w-]+>$"), "")
}

// Lists the files of a Rust module tree from its `mod` lines at the top level, each followed by its children.
#let modules(dir, file) = {
  let parts = file.split("/")
  let here = parts.slice(0, -1).map(p => p + "/").join(default: "")
  let under = if parts.last() in ("lib.rs", "main.rs") { here } else { file.slice(0, -3) + "/" }
  let found = (file,)
  for m in read(dir + file).matches(regex("(?m)^(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+);")) {
    found += modules(dir, under + m.captures.at(0) + ".rs")
  }
  found
}

// Lists the Typst files a chapter reaches through its `#include` and `#import` lines, each once.
#let chapters(dir, file, seen: ()) = {
  let found = seen + (file,)
  for m in read(dir + file).matches(regex("#(?:include|import)\s+\"([^\"@][^\"]*)\"")) {
    let next = m.captures.at(0)
    if next not in found { found = chapters(dir, next, seen: found) }
  }
  found
}

// Returns a path relative to docs_polaroid/ as seen from the top of the repository.
#let shown(path) = if path.starts-with("../") { path.slice(3) } else { "docs_polaroid/" + path }

// Sets a line of text, with each part between backticks as code.
#let quoted(line) = line.split("`").enumerate().map(((i, t)) => if calc.odd(i) { raw(t) } else { t }).join()

// Draws a directory as a tree, each file beside its first line.
#let tree(dir, paths) = {
  let rows = ()
  let directories = ()
  for p in paths {
    let parts = p.split("/")
    for i in range(parts.len() - 1) {
      let directory = parts.slice(0, i + 1).join("/")
      if directory not in directories {
        directories.push(directory)
        rows.push((depth: i, name: parts.at(i) + "/", says: none))
      }
    }
    rows.push((depth: parts.len() - 1, name: parts.last(), says: first-line(dir + p)))
  }
  let last(i) = {
    let d = rows.at(i).depth
    let next = rows.slice(i + 1).find(r => r.depth <= d)
    next == none or next.depth < d
  }
  let guides = calc.max(..rows.map(r => r.depth)) + 1
  let tick(end) = {
    if end { place(line(start: (0pt, -2.5pt), end: (0pt, 4pt), stroke: 0.5pt + faint)) }
    place(line(start: (0pt, 4pt), end: (3mm, 4pt), stroke: 0.5pt + faint))
  }
  let cells = (grid.cell(colspan: guides + 1, text(font: "DejaVu Sans Mono", size: 7.5pt, weight: "bold", shown(dir))), [])
  for (i, r) in rows.enumerate() {
    for g in range(r.depth) {
      let open = rows.slice(0, i).rev().position(a => a.depth == g)
      cells.push(grid.cell(stroke: if not last(i - 1 - open) { (left: 0.5pt + faint) } else { none }, []))
    }
    cells.push(grid.cell(stroke: if not last(i) { (left: 0.5pt + faint) } else { none }, tick(last(i))))
    cells.push(grid.cell(colspan: guides - r.depth, text(font: "DejaVu Sans Mono", size: 7.5pt, r.name)))
    cells.push(text(size: 7.5pt, fill: faint, if r.says != none { quoted(r.says) }))
  }
  set par(justify: false, leading: 0.4em)
  block(breakable: false, grid(
    columns: (4mm,) * guides + (auto, 1fr),
    column-gutter: (0pt,) * guides + (8pt,),
    inset: (x, y) => if x < guides { (x: 0pt, y: 2.5pt) } else { (x: 1pt, y: 2.5pt) },
    ..cells,
  ))
}

// Returns how far a line is indented.
#let indent(l) = l.len() - l.trim(at: start).len()

// Returns the language for colouring a file, from its extension.
#let language(path) = (rs: "rust", typ: "typst", json: "json", toml: "toml").at(path.split(".").last(), default: none)

// Finds the item `name` in a Rust file with its `///` line, and its body and `#[..]` if asked.
#let item(name, body: true, attributes: false) = (lines, path) => {
  let head = regex("^\s*(pub(\([^)]*\))?\s+)?(const\s+|async\s+|unsafe\s+|extern\s+\"C\"\s+)*(fn|struct|enum|trait|type|const|static|mod)\s+" + name + "\b")
  let at = lines.enumerate().filter(((_, l)) => l.match(head) != none).map(((i, _)) => i)
  assert(at.len() == 1, message: path + ": " + str(at.len()) + " items are called `" + name + "`; one was looked for")
  let first = at.first()
  let depth = indent(lines.at(first))
  let close = lines.slice(first).position(l => indent(l) == depth and (l.ends-with(";") or l.trim() in ("}", "};")))
  assert(close != none, message: path + ": the end of `" + name + "` was not found")
  let to = first + close
  let docs = lines.slice(0, first).rev().position(l => not (l.trim().starts-with("///") or l.trim().starts-with("#[")))
  let from = first - if docs == none { first } else { docs }
  let notes = lines.slice(from, first).filter(l => l.trim().starts-with("///") or (attributes and l.trim().starts-with("#[")))
  let rest = lines.slice(first, to + 1)
  if not body {
    let open = rest.position(l => indent(l) == depth and l.ends-with("{"))
    if open != none { rest = rest.slice(0, open) + (rest.at(open) + " … }",) }
  }
  (from: from, to: to, lines: notes + rest)
}

// Finds the lines from the first with `begin` to the next with `end`, or to the end of the file.
#let part(begin, end: none) = (lines, path) => {
  let from = lines.position(l => l.contains(begin))
  assert(from != none, message: path + ": no line holds `" + begin + "`")
  let close = if end == none { lines.slice(from).len() - 1 - lines.rev().position(l => l.trim() != "") } else { lines.slice(from).position(l => l.contains(end)) }
  assert(close != none, message: path + ": no line after `" + begin + "` holds `" + end + "`")
  (from: from, to: from + close, lines: lines.slice(from, from + close + 1))
}

// Shows parts of a file, with a faint `…` for what is left out and the file's name below.
#let snip(path, ..finds) = {
  let lines = read(path).split("\n")
  let spans = finds.pos().map(f => f(lines, path)).sorted(key: s => s.from)
  let end = lines.len() - 1 - lines.rev().position(l => l.trim() != "")
  let gap(a, b, at) = if lines.slice(a, b).any(l => l.trim() != "") { (at + "…",) } else if a > 0 and a < b { ("",) } else { () }
  let out = ()
  let next = 0
  for s in spans {
    let first = s.lines.first()
    out += gap(next, s.from, " " * indent(first)) + s.lines
    next = s.to + 1
  }
  out += gap(next, end + 1, "")
  block(breakable: false, below: 1.2em, {
    show raw.line: it => if it.text.trim() == "…" { text(fill: faint, it) } else { it }
    show "…": set text(fill: faint)
    raw(out.join("\n"), lang: language(path), block: true)
    v(-0.7em)
    align(right, text(size: 7pt, fill: faint, shown(path)))
  })
}

// Shows the tests of a file by name, and nothing else of the file.
#let example(path, ..names) = snip(path, ..names.pos().map(n => item(n)))

// Sets code in the small type of a picture.
#let code(body) = text(font: "DejaVu Sans Mono", size: 7pt, body)

// What a caller gives the core, and what it can ask of what comes back.
#let surface = drawing(
  spacing: (9mm, 6mm),
  node((0, 0), code[plant.json], stroke: none, name: <file>),
  piece((1, 0), "document", named(`Document`, [the file, field for field]), name: <doc>),
  piece((-0.2, 1.3), "block", named(`impl Block`, [a type and its args]), name: <block>),
  piece((1, 1.3), "registry", named(`Registry`, [blocks by name]), name: <reg>),
  piece((1, 2.3), "kernels", named(`Kernels`, [kernels by name]), name: <ker>),
  node((2.1, 2.3), code[pipeline_directory], stroke: none, name: <dir>),
  piece((2.1, 0.65), "check", named(`check`, [total and pure]), name: <check>),
  piece((3.2, 0.65), "pipeline", named(`Pipeline`, [plans and faults]), name: <pipe>),
  piece((4.6, 0.1), "pipeline", {
    set par(leading: 0.5em)
    code[faults()\ order()\ node(id).state\ node(id).enabled\ kept()\ directory()\ pipeline_directory()\ block(id)\ holes(group)]
  }, name: <asks>),
  piece((4.6, 1.3), "pipeline/plan", {
    set par(leading: 0.5em)
    code[columns(frame)\ plans(frames)\ plans_with(frames, kept)\ writes()]
  }, name: <later>),
  piece((4.6, 2), "pipeline/walk", {
    set par(leading: 0.5em)
    code[upstream(ids)\ downstream(ids)\ levels(frames, kept)]
  }, name: <walks>),
  piece((3.2, 2), "polaroid_run", named(`polaroid_run`, [frames, files written]), name: <run>),
  edge(<file>, <doc>, "-|>", [load], label-side: left),
  edge(<doc>, <file>, "-|>", [save], bend: 40deg, label-side: left),
  edge(<block>, <reg>, "-|>", [by name], label-side: left),
  edge(<doc>, <check>, "-|>"),
  edge(<reg>, <check>, "-|>"),
  edge(<ker>, <check>, "-|>"),
  edge(<dir>, <check>, "-|>"),
  edge(<check>, <pipe>, "-|>"),
  edge(<pipe>, <asks>, "-|>", [asks]),
  edge(<pipe>, <later>, "-|>"),
  edge(<pipe>, <walks>, "-|>"),
  edge(<pipe>, <run>, "-|>"),
)

// The steps of `check`, what each gives the next, and the stages of the faults each can make.
#let steps = {
  let names = ("file", "unfold", "read", "graph", "targets", "columns")
  let says = ([version, ids, `keep`, names, groups, libraries, output directory, expressions], [groups become nodes with paths], [args become blocks; holes typed], [wires, loops; the order], [one file written twice, or read and written], [faults spread; one step at a time, no rows])
  let passes = ([the same `Document`; or a `Pipeline` with no nodes], [flat nodes, ids as paths: `left/keep`], [per node: a block, or its fault], [the nodes in order; open inputs], [the same, with faults between nodes], [the columns of each frame])
  let stages = (("File",), ("Graph",), ("Args", "Panic"), ("Graph", "Args"), ("Args",), ("Graph", "Plan", "Columns", "Panic"))
  drawing(
    spacing: (8mm, 7mm),
    piece((0, 0), "document", named(`Document`, none), name: <in>),
    piece((1.3, 3.5), "registry", named(`Registry`, [ports, blocks]), name: <reg>),
    ..names.enumerate().map(((i, n)) => (
      piece((0, i + 1), "check/" + n, named(raw(n), says.at(i)), width: 34mm, name: label(n)),
      node((2, i + 1), text(size: 7pt, fill: faint)[faults at #stages.at(i).map(s => raw(s)).join(", ")], stroke: none, name: label("f-" + n)),
      edge(label(n), label("f-" + n), "--", stroke: 0.5pt + faint.lighten(40%)),
    )).flatten(),
    piece((0, 7), "pipeline", named(`Pipeline`, none), name: <out>),
    edge(<in>, <file>, "-|>"),
    ..names.enumerate().map(((i, n)) => edge(label(n), label(names.at(i + 1, default: "out")), "-|>",
      if passes.at(i) != none { text(size: 7pt, passes.at(i)) }, label-side: right)),
    edge(<reg>, <graph>, "-|>"),
    edge(<reg>, <read>, "-|>"),
  )
}

// The table of concerns, row by row: the concern, the crates that own it, and its piece.
#let who-knows-what = concerns((
  ([the file format, loading and saving], ("polaroid_core",), "document"),
  ([names, holes and groups], ("polaroid_core",), "names"),
  ([checking: faults and columns], ("polaroid_core",), "check"),
  ([the plans of Polars], ("polaroid_core",), "pipeline/plan"),
  ([running: targets, kept frames level by level, then the rest], ("polaroid_run",), "polaroid_run"),
  ([the blocks themselves], ("polaroid_builtins", "polaroid_plot"), "polaroid_builtins"),
  ([kept frames between edits, while nothing above them changed], ("polaroid_session",), "sessions"),
  ([a worker process that can end a running collect], ("polaroid_work",), "child"),
  ([one picture of a plot, drawn from the kept rows above it], ("polaroid_work", "polaroid_gui"), "child"),
  ([the block `plot`, over Zink's plot spec], ("polaroid_plot",), "polaroid_plot"),
  ([edits of a document], ("polaroid_edit",), "polaroid_edit"),
  ([the checkpoints of a pipeline file], ("polaroid_history",), "polaroid_history"),
  ([the widgets: theme, board, table], ("polaroid_iced",), "polaroid_iced"),
  ([the methods of expressions], ("polaroid_builtins",), "methods"),
  ([the canvas, the cards and their forms, the window], ("polaroid_gui",), "polaroid_gui"),
  ([the command line], ("polaroid",), "polaroid/cli"),
))

// Draws a record as a box: its type, then each field and its value, new fields in the accent colour.
#let record(name, fields) = {
  set par(justify: false)
  text(size: 8pt, weight: "bold", name)
  v(-4pt)
  grid(
    columns: 2,
    column-gutter: 5pt,
    row-gutter: 4pt,
    align: left,
    ..fields.map(((field, holds, new)) => (code(field), text(fill: if new { accent } else { ink }, code(holds)))).flatten(),
  )
}

// How a block's refusal becomes a fault: the core adds the stage, and the caller adds the node.
#let refusal = drawing(
  spacing: (16mm, 4mm),
  piece((0, 0), "fault", record(`Refusal`, (("at", "/n", true), ("row", "None", true), ("why", "\"refused\"", true))), name: <r>),
  piece((1, 0), "fault", record(`Fault`, (("node", "None", false), ("stage", "Plan", true), ("at", "/n", false), ("row", "None", false), ("why", "\"refused\"", false))), name: <f>),
  piece((2, 0), "check", record(`Fault`, (("node", "left/keep", true), ("stage", "Plan", false), ("at", "/n", false), ("row", "None", false), ("why", "\"refused\"", false))), name: <n>),
  node((0, 1), text(size: 7pt, fill: faint)[a block's `plan` returns it], stroke: none),
  node((1, 1), text(size: 7pt, fill: faint)[`Fault::refused` adds the stage], stroke: none),
  node((2, 1), text(size: 7pt, fill: faint)[`check` adds the node], stroke: none),
  edge(<r>, <f>, "-|>"),
  edge(<f>, <n>, "-|>"),
)

// A frame split at its last `/` into the node, which may be a path, and the output.
#let frame-split = chip("id", inset: (x: 12pt, y: 8pt), grid(
  columns: 3,
  column-gutter: 2pt,
  row-gutter: 5pt,
  align: center,
  grid.cell(stroke: (bottom: 0.6pt + accent), inset: (bottom: 3pt), text(size: 10pt, code("left/keep"))),
  text(size: 10pt, code("/")),
  grid.cell(stroke: (bottom: 0.6pt + accent), inset: (bottom: 3pt), text(size: 10pt, code("frame"))),
  text(size: 7pt)[the node: the use `left`, then `keep`], [], text(size: 7pt)[the output],
))

// A use of a group in a file, and the flat nodes it becomes, with paths as ids.
#let unfolding = drawing(
  spacing: (12mm, 7mm),
  piece((0, 0), "document", code[trips], name: <trips>),
  piece((1.3, 0), "document", code[left: export], name: <left>),
  piece((0.6, 1), "document", code[rows: input], name: <rows>),
  piece((1.9, 1), "document", code[keep: filter], name: <keep>),
  piece((3.2, 1), "document", code[written: output], name: <written>),
  node(enclose: (<rows>, <written>), stroke: (paint: accent, thickness: 0.5pt, dash: "dotted"), inset: 7pt, name: <group>),
  node((4.15, 1), text(size: 7pt, fill: faint)[the group \ `export`], stroke: none),
  node((3.2, 0), text(size: 7pt, fill: faint)[the file], stroke: none),
  edge(<trips>, <left>, "-|>", code[trips/frame], label-side: left),
  edge(<left>, <group>, "..", text(size: 7pt)[uses], label-side: left),
  edge(<rows>, <keep>, "-|>"),
  edge(<keep>, <written>, "-|>"),
  piece((0, 2.6), "check", code[trips], name: <t2>),
  piece((1.5, 2.6), "check", code[left/rows], name: <r2>),
  piece((3.1, 2.6), "check", code[left/keep], name: <k2>),
  piece((4.7, 2.6), "check", code[left/written], name: <w2>),
  node((2.2, 1.85), text(size: 7pt, fill: faint)[`unfold` #sym.arrow.b], stroke: none),
  edge(<t2>, <r2>, "-|>", code[trips/frame], label-side: left),
  edge(<r2>, <k2>, "-|>", code[left/rows/frame], label-side: left),
  edge(<k2>, <w2>, "-|>", code[left/keep/frame], label-side: left),
)

// Shows a small picture of one way to use polaroid.
#let usage(title, body) = block(width: 100%, breakable: false, above: 1em, below: 1em, {
  text(size: 8pt, weight: "bold", title)
  v(-2pt)
  align(center, body)
})

// The command line: load, the plugins that may load, check, run.
#let by-command-line = drawing(
  spacing: (7mm, 7mm),
  node((0, 0.5), code[polaroid run plant.json], stroke: none, name: <cmd>),
  piece((1.1, 0.5), "document", named(`load`, [a `Document`]), name: <load>),
  piece((2.2, 0.5), "polaroid_library", named([plugins], [those that may load]), name: <plugins>),
  piece((3.3, 0.5), "check", named(`check`, [the built-in blocks, \ the kernels]), name: <check>),
  piece((4.5, 0), "polaroid/cli", named([faults], [JSON and lines]), name: <faults>),
  piece((4.5, 1), "polaroid_run", named(`polaroid_run`, [files written, a log]), name: <run>),
  edge(<cmd>, <load>, "-|>"),
  edge(<load>, <plugins>, "-|>"),
  edge(<plugins>, <check>, "-|>"),
  edge(<check>, <faults>, "-|>"),
  edge(<check>, <run>, "-|>"),
)

// The editor: an edit makes a new document, a check shows what is wrong, the runner runs it.
#let by-editor = drawing(
  spacing: (9mm, 4mm),
  piece((0, 0.5), "document", named(`Document`, [what the editor holds]), name: <doc>),
  piece((0, 1.7), "polaroid_edit", named([an edit], [rename, wire, group, paste]), name: <edit>),
  piece((1.3, 0.5), "check", named(`check`, [after every edit]), name: <check>),
  piece((2.6, 0), "polaroid_gui", named([faults, columns], [on the cards]), name: <shown>),
  piece((2.6, 1), "sessions", named([the worker], [its session, the runner]), name: <runner>),
  piece((3.9, 1), "polaroid_gui", named([frames], [on the cards]), name: <frames>),
  edge(<doc>, <edit>, "-|>", bend: 30deg),
  edge(<edit>, <doc>, "-|>", bend: 30deg, text(size: 7pt)[a new document], label-side: left),
  edge(<doc>, <check>, "-|>"),
  edge(<check>, <shown>, "-|>"),
  edge(<check>, <runner>, "-|>"),
  edge(<runner>, <frames>, "-|>"),
)

// A block author: a type with its args, `impl Block`, registered under a name a file uses.
#let by-block-author = drawing(
  spacing: (10mm, 6mm),
  piece((0, 0.5), "block", {
    set align(left)
    code("#[derive(Deserialize, JsonSchema)]\nstruct Keep { predicates: Vec<Expr> }\n\nimpl Block for Keep {\n    const INPUTS = [\"frame\"];\n    const OUTPUTS = [\"frame\"];\n    fn plan(..) -> Result<[LazyFrame; 1], Refusal>\n}")
  }, name: <type>),
  piece((1, 0), "registry", code("Registry::new([block::<Keep, _, _>(\"keep\")])"), name: <reg>),
  piece((1, 1), "document", code("{ \"block\": \"keep\", \"args\": .. }"), name: <node>),
  edge(<type>, <reg>, "-|>"),
  edge(<reg>, <node>, "-|>", text(size: 7pt)[a file names it], label-side: left),
)

// A program of its own: its own blocks beside the built-in ones, with the same command line.
#let by-own-program = drawing(
  spacing: (10mm, 3mm),
  piece((0, 0), "polaroid_builtins", named(`polaroid_builtins`, [the built-in blocks]), name: <builtin>),
  piece((0, 1), "own-blocks", named([its own blocks], [beside the built-in ones]), name: <own>),
  piece((1.3, 0.5), "registry", named([its `Registry`], none), name: <reg>),
  piece((2.6, 0.5), "own-program", named([the command line], [of polaroid, given that registry]), name: <cli>),
  node((3.9, 0.5), text(size: 7pt, fill: faint)[its own pipeline files], stroke: none, name: <files>),
  edge(<builtin>, <reg>, "-|>"),
  edge(<own>, <reg>, "-|>"),
  edge(<reg>, <cli>, "-|>"),
  edge(<cli>, <files>, "-|>"),
)
