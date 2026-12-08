// Once a frame (via `ClientGame::finish_render_frame`): inputs, nearby entities/blocks, and
// opening Frontier's settings page when requested by the keybinding or `/frontier settings`.
fn frontier_frame(game: &mut crate::game::ClientGame<'_>) {
    crate::game::frontier_glue::frame(game);
}
