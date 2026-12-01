// The Zink handbook. Compile it from the repository: typst compile --root . docs_zink/handbook.typ docs_zink/handbook.pdf
#import "../docs_polaroid/lib.typ": *

#show: handbook.with(
  title: "Zink",
  subtitle: "The handbook of the plotting crates",
)

#include "crates.typ"
#include "care.typ"
#include "glossary.typ"
#include "use.typ"
#include "spec.typ"
#include "tests.typ"
