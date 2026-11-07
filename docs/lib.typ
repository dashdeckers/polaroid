// The look of the handbook and the pieces its chapters are built from.

#let ink = rgb("#1f2933")
#let faint = rgb("#6b7785")
#let wash = rgb("#f4f6f8")
#let accent = rgb("#2f6f9f")

#let handbook(title: none, subtitle: none, body) = {
  set document(title: title)
  set page(
    paper: "a4",
    margin: (x: 24mm, top: 24mm, bottom: 26mm),
    numbering: "1",
    footer: context {
      set text(size: 8pt, fill: faint)
      grid(
        columns: (1fr, auto),
        title, counter(page).display("1"),
      )
    },
  )
  set text(size: 10pt, fill: ink, lang: "en")
  set par(justify: true, leading: 0.62em, spacing: 0.95em)
  set heading(numbering: "1.1")
  show heading.where(level: 1): it => {
    pagebreak(weak: true)
    block(below: 1.1em, text(size: 20pt, weight: "bold", it))
  }
  show heading.where(level: 2): it => block(above: 1.6em, below: 0.8em, text(size: 13pt, it))
  show raw.where(block: false): it => box(
    fill: wash,
    inset: (x: 2.5pt),
    outset: (y: 2.5pt),
    radius: 2pt,
    text(size: 0.92em, it),
  )
  show raw.where(block: true): it => block(
    width: 100%,
    fill: wash,
    inset: 8pt,
    radius: 3pt,
    text(size: 8.2pt, it),
  )

  align(center + horizon, {
    text(size: 34pt, weight: "bold", title)
    v(4pt)
    text(size: 13pt, fill: faint, subtitle)
  })
  pagebreak()
  outline(depth: 2, indent: auto)
  body
}

// A remark beside the text: what a section is for, or what is still undecided.
#let note(kind: "Note", colour: accent, body) = block(
  width: 100%,
  inset: (left: 10pt, y: 6pt, right: 6pt),
  stroke: (left: 2pt + colour),
  breakable: false,
  {
    text(size: 8pt, weight: "bold", fill: colour, upper(kind))
    parbreak()
    body
  },
)

// A file of tests, shown as it is: the tests are the handbook's examples.
#let tests(path) = raw(read(path), lang: "rust", block: true)
