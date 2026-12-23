// The handbook. Compile it from the repository: typst compile --root . docs_polaroid/handbook.typ docs_polaroid/handbook.pdf
#import "lib.typ": *

#show: handbook.with(
  title: "Polaroid",
  subtitle: "The developer handbook",
)

#include "overview.typ"
#include "core.typ"
#include "run.typ"
#include "cli.typ"
#include "session.typ"
#include "builtins.typ"
#include "plugin.typ"
#include "utils.typ"
#include "library.typ"
#include "trust.typ"
#include "plot.typ"
#include "edit.typ"
#include "form.typ"
#include "chain.typ"
#include "history.typ"
#include "work.typ"
#include "iced.typ"
#include "gui.typ"
