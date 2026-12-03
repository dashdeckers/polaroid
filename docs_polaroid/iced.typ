// The chapter of the toolkit: the window's theme and its widgets, which know of iced alone.
#import "figures.typ": *

= The toolkit <iced>

The crate `polaroid_iced` is what the window is drawn with: a theme, and widgets that know of
iced and of nothing else. No type of a pipeline, a document or a worker is named in it, so a
widget is tested by what it draws and tells, with no file behind it. It is taken from the old
editor's toolkit piece by piece, each piece with the step of the build that first uses it; the faces of its text are Zink's, so a window and the pictures
in it are set alike.

== The theme

#snip("../polaroid_iced/src/theme.rs", item("light", body: false), item("dark", body: false), item("settings", body: false))

Every colour, size and space of the window is named once, in `theme`, and a widget reads it
there: no file of a widget has a colour or a number of pixels of its own. The colours are the
roles of Material Design 3 in its baseline schemes, with two roles more, for what succeeded and
for what warns.

#snip("../polaroid_iced/src/theme/scheme.rs", item("Role"), item("Scheme"))

- *A theme gives its scheme back.* A style is a function of iced's `Theme`, and reads the scheme
  it is drawn in from it; iced's own styles are drawn in the same roles, through the palette the
  scheme gives.
  #example("iced/theme.rs", "a_theme_gives_its_scheme_back")
- *Every role reads on its colour and on its container.* The contrast is WCAG's, and 4.5 is what
  it asks of text.
  #example("iced/theme.rs", "every_role_reads_on_its_colour_and_on_its_container")
- *Text reads on every surface: plain, quiet, as a warning and as an error.* So does a tooltip on
  its own ground, and a placeholder in the well of a field.
  #example("iced/theme.rs", "text_reads_on_every_surface_plain_quiet_warning_and_in_error")
- *A layer over a colour mixes them by its opacity.* A hover, a press, a tint and a veil are all
  one colour laid over another, by the opacities of `theme::opacity`.
  #snip("../polaroid_iced/src/theme/color.rs", item("over", body: false), item("contrast", body: false))
  #example("iced/theme.rs", "a_layer_over_a_colour_mixes_them_by_its_opacity")
- *Text is set in the faces of the plots, on lines of whole pixels.* `settings` loads the faces
  and is what a window and a simulator of it are started with, so a test measures text as the
  window draws it.
  #snip("../polaroid_iced/src/theme/scale.rs", item("size"), item("line"))
  #example("iced/theme.rs", "text_is_set_in_the_faces_of_the_plots_on_lines_of_whole_pixels")
- *A card is filled a step above the window and outlined quietly.* How high a surface lies is an
  `Elevation`: the container it is filled with and the shadow it casts.
  #snip("../polaroid_iced/src/theme/elevation.rs", item("Elevation"))
  #example("iced/theme.rs", "a_card_is_filled_a_step_above_the_window_and_outlined_quietly")
