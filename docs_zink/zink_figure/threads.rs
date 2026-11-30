//! Which of zink_figure's types cross threads: compile-time assertions.
//! The `Plot` widget's pool renders drawing lists, each thread with its
//! own renderer; a `Figure`, its `Held` scales and its `Resolved` layout
//! stay on the thread that built them (marks and scales are boxed trait
//! objects without a `Send` bound).

use zink_figure::cache::Cache;
use zink_figure::{Target, Theme, hit};

const fn send_sync<T: Send + Sync>() {}

#[cfg(feature = "png")]
const fn send<T: Send>() {}

const _: () = {
    send_sync::<zink_list::List>();
    send_sync::<zink_list::Bounds>();
    send_sync::<zink_list::Outlines>();
    send_sync::<zink_text::Fonts>();
    send_sync::<zink_text::Cache>();
    send_sync::<zink_text::Text>();
    send_sync::<Cache>();
    send_sync::<Theme>();
    send_sync::<Target>();
    send_sync::<hit::Index>();
};

#[cfg(feature = "png")]
const _: () = {
    send::<zink_raster::Renderer>();
    send_sync::<zink_raster::Image>();
    send_sync::<zink_raster::Settings>();
};
