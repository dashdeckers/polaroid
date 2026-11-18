// The handbook. Compile this file: typst compile docs/handbook.typ
#import "lib.typ": *

#show: handbook.with(
  title: "Polaroid",
  subtitle: "The developer handbook",
)

#include "overview.typ"
#include "core.typ"
#include "run.typ"
#include "cli.typ"
#include "builtins.typ"
#include "plugin.typ"
#include "utils.typ"
#include "library.typ"
#include "trust.typ"
#include "plot.typ"
