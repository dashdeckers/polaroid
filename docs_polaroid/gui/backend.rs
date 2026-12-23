//! What the window draws with.

use iced::wgpu::{Backends, Instance};

#[test]
fn the_window_never_draws_with_opengl() {
    let apis = Instance::enabled_backend_features();
    assert!(!apis.contains(Backends::GL));
    // `wgpu` is named for its APIs alone, and iced has none if it uses another version
    assert!(!apis.is_empty());
}
