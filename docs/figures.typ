// The handbook's pictures, and the parts of files it shows, read from the files themselves.
#import "lib.typ": *
#import "@preview/fletcher:0.5.8": diagram, edge, node

// What stands today; a piece not named here is planned. Change a piece here when it lands.
#let state = (
  polaroid_core: "building",
  id: "built",
  fault: "built",
  document: "built",
  schema: "building",
  names: "building",
  run: "open",
  drawing: "open",
  trails: "open",
)

// The stroke, fill and ink of a piece by its state.
#let look(key) = {
  let now = state.at(key, default: "planned")
  if now == "built" { (0.8pt + accent, accent.lighten(86%), ink) }
  else if now == "building" { ((paint: accent, thickness: 0.8pt, dash: "dashed"), accent.lighten(94%), ink) }
  else if now == "open" { ((paint: faint, thickness: 0.8pt, dash: "dotted"), white, faint) }
  else { ((paint: faint, thickness: 0.6pt, dash: "dashed"), white, faint) }
}

// A box drawn as its piece's state, outside a diagram.
#let chip(key, body, width: auto, inset: (x: 5pt, y: 4pt)) = {
  let (stroke, fill, colour) = look(key)
  box(width: width, inset: inset, radius: 3pt, stroke: stroke, fill: fill, text(fill: colour, body))
}

// A node of a diagram drawn as its piece's state.
#let piece(pos, key, body, ..args) = {
  let (stroke, fill, colour) = look(key)
  node(pos, text(fill: colour, body), stroke: stroke, fill: fill, corner-radius: 3pt, inset: 5pt, ..args)
}

// A name above a short line of what it is, as a box in a picture holds them.
#let named(name, what) = {
  set par(justify: false, leading: 0.45em)
  text(size: 8pt, weight: "bold", name)
  if what != none { linebreak(); text(size: 7pt, what) }
}

// A small empty box drawn as a piece's state: the key's sample, and a mark in a table.
#let swatch(key) = box(chip(key, h(5mm), inset: (y: 3pt)))

// The key to the states, set under a picture.
#let legend = {
  set text(size: 7pt)
  let entry(key, words) = swatch(key) + h(3pt) + text(fill: faint, words)
  align(center, stack(dir: ltr, spacing: 12pt,
    entry("id", [built]),
    entry("polaroid_core", [being built]),
    entry("planned", [planned]),
    entry("run", [planned, and not decided]),
  ))
}

// A picture with the key to its states under it.
#let figured(body) = block(width: 100%, breakable: false, above: 1.2em, below: 1.4em, {
  align(center, body)
  v(6pt)
  legend
})

// A diagram in the handbook's lines: thin edges, small labels.
#let drawing(..args) = diagram(
  node-shape: rect,
  node-stroke: 0.6pt + faint,
  edge-stroke: 0.6pt + faint,
  label-size: 7pt,
  mark-scale: 70%,
  ..args,
)

// The crates and what each uses besides the core, which every one of them uses.
#let crates = drawing(
  spacing: (6mm, 9mm),
  piece((2.25, 0), "polaroid", named(`polaroid`, [the binary: the command line \ and the editor's window]), name: <bin>),
  piece((1.5, 1), "polaroid_gui", named(`polaroid_gui`, [the editor: canvas, cards]), name: <gui>),
  piece((3, 1), "polaroid_plot", named(`polaroid_plot`, [plot blocks; where they \ draw is not decided]), name: <plot>),
  piece((4.5, 1), "polaroid_blocks", named(`polaroid_blocks`, [the built-in blocks]), name: <blocks>),
  piece((0, 2), "polaroid_edit", named(`polaroid_edit`, [edits of a document]), name: <edit>),
  piece((1, 2), "polaroid_run", named(`polaroid_run`, [sessions, a child \ process, Stop]), name: <runner>),
  piece((2, 2), "polaroid_methods", named(`polaroid_methods`, [expressions as \ method chains]), name: <methods>),
  piece((3, 2), "polaroid_card", named(`polaroid_card`, [`trait Card: Block`: \ forms and tiles]), name: <card>),
  piece((2.25, 3), "polaroid_core", named(`polaroid_core`, [`check(document, registry) -> Pipeline`; every crate above uses it]),
    enclose: ((0, 3), (4.5, 3)), name: <core>),
  edge(<bin>, <gui>, "-|>"),
  edge(<bin>, <plot>, "-|>"),
  edge(<bin>, <blocks>, "-|>"),
  edge(<gui>, <edit>, "-|>"),
  edge(<gui>, <runner>, "-|>"),
  edge(<gui>, <methods>, "-|>"),
  edge(<gui>, <card>, "-|>"),
  edge(<plot>, <card>, "-|>"),
)

// The modules of the core in their line, each using only those above it.
#let core-line = (
  (key: "id", says: [`NodeId`, `FrameId`, `Name`, and the rules of an id]),
  (key: "fault", says: [`Fault`, `Stage`, `Refusal`, `Pointer`; a panic caught as a fault]),
  (key: "document", says: [`Document`, `Node`, `Group`: the file, field for field; load, save]),
  (key: "schema", says: [walking a JSON schema; Polars' schema of an expression]),
  (key: "names", says: [what `$expr`, `$value` and `$arg` mean, and where they go]),
  (key: "block", says: [`Block`, `Input`; `Sink`, `Target`; `Write`]),
  (key: "registry", says: [`Registry`: blocks by name, one erased type, their schemas]),
  (key: "pipeline", says: [`Pipeline` as a type: what `check` gives]),
  (key: "check", says: [`check`: file, unfold, graph, read, targets, columns]),
  (key: "pipeline/plan", says: [the real plans, built when asked; upstream, downstream]),
  (key: "run", says: [collect the plans and perform the writes; not designed yet]),
)

// The line of modules as a column of boxes, top first, each pointing up at what it may use.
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

// One mark in the matrix of concerns: a sample of its piece's state, or a `?` where it is not decided.
#let mark(key) = if state.at(key, default: "planned") == "open" { text(size: 8pt, weight: "bold", fill: faint)[?] } else { swatch(key) }

// The crates as the matrix of concerns names them, left to right.
#let crate-columns = (
  ("polaroid_core", "core"), ("polaroid_blocks", "blocks"), ("polaroid_edit", "edit"), ("polaroid_run", "run"),
  ("polaroid_card", "card"), ("polaroid_methods", "methods"), ("polaroid_plot", "plot"), ("polaroid_gui", "gui"),
  ("polaroid", "polaroid"),
)

// Who knows what: each concern, the crates that hold it, and the piece whose state it shows.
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

// The first line a file says of itself: its first comment, or else its first heading.
#let first-line(path) = {
  let found = read(path).split("\n").find(l => l.starts-with("//") or l.starts-with("= "))
  assert(found != none, message: path + " says nothing of itself: give it a first `//!` line")
  found.replace(regex("^(//!?|=)\s*"), "").replace(regex("\s*<[\w-]+>$"), "")
}

// The files of a Rust module tree, read from its `mod` lines, each followed by its children.
#let modules(dir, file) = {
  let parts = file.split("/")
  let here = parts.slice(0, -1).map(p => p + "/").join(default: "")
  let under = if parts.last() in ("lib.rs", "main.rs") { here } else { file.slice(0, -3) + "/" }
  let found = (file,)
  for m in read(dir + file).matches(regex("(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+);")) {
    found += modules(dir, under + m.captures.at(0) + ".rs")
  }
  found
}

// The Typst files a chapter reaches through its `#include` and `#import` lines, each once.
#let chapters(dir, file, seen: ()) = {
  let found = seen + (file,)
  for m in read(dir + file).matches(regex("#(?:include|import)\s+\"([^\"@][^\"]*)\"")) {
    let next = m.captures.at(0)
    if next not in found { found = chapters(dir, next, seen: found) }
  }
  found
}

// A path relative to docs/ as it is written from the top of the repository.
#let shown(path) = if path.starts-with("../") { path.slice(3) } else { "docs/" + path }

// A line of plain text in which each `…` between backticks is set as code.
#let quoted(line) = line.split("`").enumerate().map(((i, t)) => if calc.odd(i) { raw(t) } else { t }).join()

// A folder as a tree, each file beside the first line it says of itself.
#let tree(dir, paths) = {
  let rows = ()
  let folders = ()
  for p in paths {
    let parts = p.split("/")
    for i in range(parts.len() - 1) {
      let folder = parts.slice(0, i + 1).join("/")
      if folder not in folders {
        folders.push(folder)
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

// How far a line is indented.
#let indent(l) = l.len() - l.trim(at: start).len()

// The language that colours a file, by the end of its name.
#let language(path) = (rs: "rust", typ: "typst", json: "json", toml: "toml").at(path.split(".").last(), default: none)

// Finds the item `name` of a Rust file, its `///` line too: a fn, a test, a struct, a trait; `body: false` leaves out what is in its braces.
#let item(name, body: true) = (lines, path) => {
  let head = regex("^\s*(pub(\([^)]*\))?\s+)?(const\s+|async\s+|unsafe\s+)*(fn|struct|enum|trait|type|const|static|mod)\s+" + name + "\b")
  let at = lines.enumerate().filter(((_, l)) => l.match(head) != none).map(((i, _)) => i)
  assert(at.len() == 1, message: path + ": " + str(at.len()) + " items are called `" + name + "`; one was looked for")
  let first = at.first()
  let depth = indent(lines.at(first))
  let close = lines.slice(first).position(l => indent(l) == depth and (l.ends-with(";") or l.trim() in ("}", "};")))
  assert(close != none, message: path + ": the end of `" + name + "` was not found")
  let to = first + close
  let docs = lines.slice(0, first).rev().position(l => not (l.trim().starts-with("///") or l.trim().starts-with("#[")))
  let from = first - if docs == none { first } else { docs }
  let notes = lines.slice(from, first).filter(l => l.trim().starts-with("///"))
  let rest = lines.slice(first, to + 1)
  if not body {
    let open = rest.position(l => indent(l) == depth and l.ends-with("{"))
    if open != none { rest = rest.slice(0, open) + (rest.at(open) + " … }",) }
  }
  (from: from, to: to, lines: notes + rest)
}

// Finds the lines from the first that holds `begin` through the next that holds `end`, or through the last line.
#let part(begin, end: none) = (lines, path) => {
  let from = lines.position(l => l.contains(begin))
  assert(from != none, message: path + ": no line holds `" + begin + "`")
  let close = if end == none { lines.slice(from).len() - 1 - lines.rev().position(l => l.trim() != "") } else { lines.slice(from).position(l => l.contains(end)) }
  assert(close != none, message: path + ": no line after `" + begin + "` holds `" + end + "`")
  (from: from, to: from + close, lines: lines.slice(from, from + close + 1))
}

// Parts of a file as the handbook shows them: what is left out is a faint `…`, and the file is named below.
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

// Tests of a file by their names: each test as it is, nothing else of the file.
#let example(path, ..names) = snip(path, ..names.pos().map(n => item(n)))

// A code name in the small type of a picture.
#let code(body) = text(font: "DejaVu Sans Mono", size: 7pt, body)

// What a caller gives the core and what it may ask of what comes back.
#let surface = drawing(
  spacing: (9mm, 6mm),
  node((0, 0), code[plant.json], stroke: none, name: <file>),
  piece((1, 0), "document", named(`Document`, [the file, field for field]), name: <doc>),
  piece((-0.2, 1.3), "block", named(`impl Block`, [a type and its args]), name: <block>),
  piece((1, 1.3), "registry", named(`Registry`, [blocks by name]), name: <reg>),
  piece((2.1, 0.65), "check", named(`check`, [total and pure]), name: <check>),
  piece((3.2, 0.65), "pipeline", named(`Pipeline`, [plans and faults]), name: <pipe>),
  piece((4.6, 0.65), "pipeline", {
    set par(leading: 0.5em)
    code[faults()\ order()\ node(id)\ plan(frame)\ columns(frame)\ writes()]
  }, name: <asks>),
  piece((3.2, 2), "run", named(`run`, [frames, files written]), name: <run>),
  edge(<file>, <doc>, "-|>", [load], label-side: left),
  edge(<doc>, <file>, "-|>", [save], bend: 40deg, label-side: left),
  edge(<block>, <reg>, "-|>", [by name], label-side: left),
  edge(<doc>, <check>, "-|>"),
  edge(<reg>, <check>, "-|>"),
  edge(<check>, <pipe>, "-|>"),
  edge(<pipe>, <asks>, "-|>", [asks]),
  edge(<pipe>, <run>, "-|>"),
)

// The steps of `check`, what passes between them, and the stages of the faults each can make.
#let steps = {
  let names = ("file", "unfold", "graph", "read", "targets", "columns")
  let says = ([version, ids, names, outputs], [groups become nodes with paths], [wires, loops; the order], [args become blocks], [two writers of one file], [one step at a time, no rows])
  let passes = ([the same `Document`; or a `Pipeline` with no nodes], [flat nodes, ids as paths: `left/keep`], [the nodes in order], [per node: a block, or its fault], [the same, with faults between nodes], none)
  let stages = (("File",), ("Graph",), ("Graph",), ("Args", "Panic"), ("Args",), ("Plan", "Columns", "Panic"))
  drawing(
    spacing: (8mm, 7mm),
    piece((0, 0), "document", named(`Document`, none), name: <in>),
    piece((1.3, 3.5), "registry", named(`Registry`, [ports, blocks]), name: <reg>),
    ..names.enumerate().map(((i, n)) => (
      piece((0, i + 1), "check", named(raw(n), says.at(i)), width: 34mm, name: label(n)),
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

// Who knows what, row by row: the concern, the crates that hold it, and the piece whose state it shows.
#let who-knows-what = concerns((
  ([the file format, loading and saving], ("polaroid_core",), "document"),
  ([names, holes and groups], ("polaroid_core",), "names"),
  ([checking: faults and columns], ("polaroid_core",), "check"),
  ([the plans of Polars], ("polaroid_core",), "pipeline/plan"),
  ([plain running, which keeps nothing], ("polaroid_core",), "run"),
  ([the blocks themselves], ("polaroid_blocks", "polaroid_plot"), "polaroid_blocks"),
  ([remembering frames, caching, signatures], ("polaroid_run",), "polaroid_run"),
  ([a child process and Stop], ("polaroid_run",), "polaroid_run"),
  ([the trails of a plot], ("polaroid_run", "polaroid_gui"), "trails"),
  ([forms and tiles], ("polaroid_card",), "polaroid_card"),
  ([drawing a plot], ("polaroid_plot", "polaroid_gui"), "drawing"),
  ([edits of a document], ("polaroid_edit",), "polaroid_edit"),
  ([expressions as method chains], ("polaroid_methods",), "polaroid_methods"),
  ([the canvas, the cards, the window], ("polaroid_gui",), "polaroid_gui"),
  ([the command line], ("polaroid",), "polaroid"),
))

// A record as a box shows it: its type, then each field and what it holds, a new field in the accent.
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

// How a block's refusal becomes a fault: the core adds the stage, and the caller the node.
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

// A frame split at its last `/`: the node, which may be a path, and the output.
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

// A use of a group in a file, and the flat nodes it becomes, ids as paths.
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

// A small picture of one way of using polaroid.
#let usage(title, body) = block(width: 100%, breakable: false, above: 1em, below: 1em, {
  text(size: 8pt, weight: "bold", title)
  v(-2pt)
  align(center, body)
})

// The command line: load, check, run.
#let by-command-line = drawing(
  spacing: (9mm, 3mm),
  node((0, 0.5), code[polaroid run plant.json], stroke: none, name: <cmd>),
  piece((1.2, 0.5), "document", named(`load`, [a `Document`]), name: <load>),
  piece((2.3, 0.5), "check", named(`check`, [the built-in blocks]), name: <check>),
  piece((3.6, 0), "polaroid", named([faults], [printed, one a line]), name: <faults>),
  piece((3.6, 1), "run", named(`run`, [frames, files written]), name: <run>),
  edge(<cmd>, <load>, "-|>"),
  edge(<load>, <check>, "-|>"),
  edge(<check>, <faults>, "-|>"),
  edge(<check>, <run>, "-|>"),
)

// The editor: an edit gives a new document, a check shows what is wrong, the runner runs.
#let by-editor = drawing(
  spacing: (9mm, 4mm),
  piece((0, 0.5), "document", named(`Document`, [what the editor holds]), name: <doc>),
  piece((0, 1.7), "polaroid_edit", named([an edit], [rename, wire, group, paste]), name: <edit>),
  piece((1.3, 0.5), "check", named(`check`, [after every edit]), name: <check>),
  piece((2.6, 0), "polaroid_gui", named([faults, columns], [on the cards]), name: <shown>),
  piece((2.6, 1), "polaroid_run", named([the runner], [a child process, Stop]), name: <runner>),
  piece((3.9, 1), "polaroid_gui", named([frames], [on the cards]), name: <frames>),
  edge(<doc>, <edit>, "-|>", bend: 30deg),
  edge(<edit>, <doc>, "-|>", bend: 30deg, text(size: 7pt)[a new document], label-side: left),
  edge(<doc>, <check>, "-|>"),
  edge(<check>, <shown>, "-|>"),
  edge(<check>, <runner>, "-|>"),
  edge(<runner>, <frames>, "-|>"),
)

// An author of a block: a type with its args, `impl Block`, registered by a name a file uses.
#let by-block-author = drawing(
  spacing: (10mm, 6mm),
  piece((0, 0.5), "block", {
    set align(left)
    code("#[derive(Deserialize, JsonSchema)]\nstruct Keep { predicates: Vec<Expr> }\n\nimpl Block for Keep {\n    const INPUTS = [\"frame\"];\n    const OUTPUTS = [\"frame\"];\n    fn plan(..) -> Result<[LazyFrame; 1], Refusal>\n}")
  }, name: <type>),
  piece((1, 0), "registry", code("registry.block::<Keep>(\"keep\")"), name: <reg>),
  piece((1, 1), "document", code("{ \"block\": \"keep\", \"args\": .. }"), name: <node>),
  edge(<type>, <reg>, "-|>"),
  edge(<reg>, <node>, "-|>", text(size: 7pt)[a file names it], label-side: left),
)

// A program of its own: its own blocks beside the built-in ones, and the same command line.
#let by-own-program = drawing(
  spacing: (10mm, 3mm),
  piece((0, 0), "polaroid_blocks", named(`polaroid_blocks`, [the built-in blocks]), name: <builtin>),
  piece((0, 1), "own-blocks", named([its own blocks], [beside the built-in ones]), name: <own>),
  piece((1.3, 0.5), "registry", named([its `Registry`], none), name: <reg>),
  piece((2.6, 0.5), "polaroid", named([the command line], [of polaroid, given that registry]), name: <cli>),
  node((3.9, 0.5), text(size: 7pt, fill: faint)[its own pipeline files], stroke: none, name: <files>),
  edge(<builtin>, <reg>, "-|>"),
  edge(<own>, <reg>, "-|>"),
  edge(<reg>, <cli>, "-|>"),
  edge(<cli>, <files>, "-|>"),
)
