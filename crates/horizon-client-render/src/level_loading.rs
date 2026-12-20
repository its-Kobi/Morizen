//! LevelLoadingScreen: "Loading terrain..." over the chunk status map and
//! the server's load progress while a world opens or a portal is crossed.
use crate::{
    hud::{HudAtlas, HudBatch},
    text::Text,
};

/// `Minecraft.doWorldLoad`: `max(5, 3) + ChunkLevel.RADIUS_AROUND_FULL_CHUNK + 1`.
pub const STATUS_RADIUS: i32 = 8;
/// `LevelLoadProgressTracker.EXPECTED_PLAYER_CHUNKS`: the 7x7 chunks
/// `PrepareSpawnTask` waits for around the player.
const PLAYER_CHUNKS: usize = 49;
/// `LevelLoadProgressTracker.PREPARE_SERVER_WEIGHT`.
const PREPARE_WEIGHT: usize = 10;

/// `ChunkStatus`, as far as the chunk status map tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Empty,
    StructureStarts,
    StructureReferences,
    Biomes,
    Terrain,
    Features,
    InitializeLight,
    Light,
    Spawn,
    Full,
}
impl Status {
    /// `LevelLoadingScreen.COLORS` (RGB).
    pub fn color(self) -> u32 {
        match self {
            Self::Empty => 0x545454,
            Self::StructureStarts => 0x999999,
            Self::StructureReferences => 0x5F6191,
            Self::Biomes => 0x80B252,
            Self::Terrain => 0x303572,
            Self::Features => 0x21C600,
            Self::InitializeLight => 0xCCCCCC,
            Self::Light => 0xFFE0A0,
            Self::Spawn => 0xF26060,
            Self::Full => 0xFFFFFF,
        }
    }
}

/// `LevelLoadingScreen.Reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    NetherPortal,
    EndPortal,
    Other,
}

/// `LevelLoadProgressTracker.get` once the server is prepared, with `ready`
/// of the player's 49 chunks loaded (no forced chunks to load first).
pub fn progress(ready: usize) -> f32 {
    let total = PREPARE_WEIGHT + PLAYER_CHUNKS;
    (PREPARE_WEIGHT + ready.min(PLAYER_CHUNKS)) as f32 / total as f32
}

/// `LevelLoadingScreen.tick`: the bar eases a fifth of the way each tick.
pub fn smooth(smoothed: f32, progress: f32) -> f32 {
    smoothed + (progress - smoothed) * 0.2
}

/// `ARGB.opaque` as the batch's RGBA.
const fn opaque(rgb: u32) -> u32 {
    0xFF00_0000 | (rgb & 0xFF) << 16 | (rgb & 0xFF00) | (rgb >> 16 & 0xFF)
}

/// `LevelLoadingScreen.extractRenderState` over its background: the text,
/// the progress bar and the chunk map, `status(x, z)` for x and z in
/// `0..=2 * STATUS_RADIUS` from the map's north-west corner.
pub fn draw(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    status: Option<&dyn Fn(i32, i32) -> Option<Status>>,
    progress: Option<f32>,
) {
    let (x_center, y_center) = ((batch.width as i32) / 2, (batch.height as i32) / 2);
    let text_top = match status {
        Some(status) => {
            // extractChunksForRendering(size 2, margin 0).
            let diameter = STATUS_RADIUS * 2 + 1;
            let start = (x_center - diameter, y_center - diameter);
            for x in 0..diameter {
                for z in 0..diameter {
                    let color = opaque(status(x, z).map_or(0, Status::color));
                    let (cx, cy) = (start.0 + x * 2, start.1 + z * 2);
                    batch.fill(atlas, cx as f32, cy as f32, 2.0, 2.0, color);
                }
            }
            y_center - STATUS_RADIUS * 2 - 9 * 3
        }
        None => y_center - 50,
    };
    let text = Text::translate("multiplayer.downloadingTerrain", &[]);
    let tw = atlas.font.width_text(&text) as i32;
    batch.text_styled(
        atlas,
        &text,
        (x_center - tw / 2) as f32,
        text_top as f32,
        u32::MAX,
        true,
    );
    if let Some(progress) = progress {
        // drawProgressBar(xCenter - 100, textTop + 12, 200, 2).
        let (left, top) = ((x_center - 100) as f32, (text_top + 9 + 3) as f32);
        batch.fill(atlas, left, top, 200.0, 2.0, opaque(0));
        let done = (progress * 200.0).round();
        batch.fill(atlas, left, top, done, 2.0, opaque(0x00FF00));
    }
}

/// `LoadingOverlay.LOGO_BACKGROUND_COLOR` (RGB: 239, 50, 61).
pub const LOGO_BACKGROUND_COLOR: u32 = opaque(0xEF323D);
/// `LoadingOverlay.LOGO_BACKGROUND_COLOR_DARK` (black).
pub const LOGO_BACKGROUND_COLOR_DARK: u32 = opaque(0x000000);

/// `LoadingOverlay.BRAND_BACKGROUND`: black when `darkMojangStudiosBackground` is set,
/// Mojang red otherwise.
pub fn brand_background(dark: bool) -> u32 {
    if dark {
        LOGO_BACKGROUND_COLOR_DARK
    } else {
        LOGO_BACKGROUND_COLOR
    }
}

/// `LoadingOverlay.MOJANG_STUDIOS_LOGO_LOCATION`, from the player's own resources.
pub const MOJANG_STUDIOS_LOGO: &str = "gui/title/mojangstudios";

/// `LoadingOverlay.extractRenderState`'s logo on a GUI `w` x `h`: the left
/// half's corner, then each half's width and height.
pub fn logo_layout(w: f32, h: f32) -> (i32, i32, i32, i32) {
    let (w, h) = (f64::from(w), f64::from(h));
    let (content_x, logo_y) = ((w * 0.5) as i32, (h * 0.5) as i32);
    let logo_height = (w * 0.75).min(h) * 0.25;
    let half_height = (logo_height * 0.5) as i32;
    let half_width = (logo_height * 4.0 * 0.5) as i32;
    (
        content_x - half_width,
        logo_y - half_height,
        half_width,
        logo_height as i32,
    )
}

/// `GuiGraphicsExtractor.fill(x0, y0, x1, y1, color)`: the corners in either order.
fn fill_corners(batch: &mut HudBatch, atlas: &HudAtlas, [x0, y0, x1, y1]: [i32; 4], color: u32) {
    let (left, right) = (x0.min(x1), x0.max(x1));
    let (top, bottom) = (y0.min(y1), y0.max(y1));
    let (w, h) = ((right - left) as f32, (bottom - top) as f32);
    batch.fill(atlas, left as f32, top as f32, w, h, color);
}

/// `LoadingOverlay.extractRenderState`: fills the frame with `BRAND_BACKGROUND`
/// (Mojang red, or black when `darkMojangStudiosBackground` is set), draws the
/// Mojang Studios logo as its two halves side by side, and the progress bar
/// at 83.25% of the height (`extractProgressBar`, unfaded), with the stage's
/// line above it.
pub fn draw_loading_overlay(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    line: &str,
    progress: f32,
    dark: bool,
) {
    let (w, h) = (batch.width, batch.height);
    batch.fill(atlas, 0.0, 0.0, w, h, brand_background(dark));
    let (x, y, half_width, logo_height) = logo_layout(w, h);
    if let Some(r) = atlas.sprites.get(MOJANG_STUDIOS_LOGO).copied() {
        // blit(.., u, v, width, height, 120, 60, 120, 120): the left half
        // samples the texture's top half from u = -0.0625, the right half its
        // bottom half from u = 0.0625 (clamped, as the logo's sampler is).
        let at = |u: f32, v: f32| {
            let (u, v) = ((u / 120.0).clamp(0.0, 1.0), v / 120.0);
            (r.u0 + (r.u1 - r.u0) * u, r.v0 + (r.v1 - r.v0) * v)
        };
        for (i, (u, v)) in [(-0.0625, 0.0), (0.0625, 60.0)].into_iter().enumerate() {
            let (u0, v0) = at(u, v);
            let (u1, v1) = at(u + 120.0, v + 60.0);
            let half = crate::hud::Rect {
                u0,
                v0,
                u1,
                v1,
                ..r
            };
            let left = x + i as i32 * half_width;
            let (lw, lh) = (half_width as f32, logo_height as f32);
            batch.rect_uv(left as f32, y as f32, lw, lh, half, u32::MAX);
        }
    }
    let bar_y = (f64::from(h) * 0.8325) as i32;
    let x_center = (w as i32) / 2;
    let [x0, y0, x1, y1] = [
        x_center - half_width,
        bar_y - 5,
        x_center + half_width,
        bar_y + 5,
    ];
    let filled = (((x1 - x0) - 2) as f32 * progress.clamp(0.0, 1.0)).ceil() as i32;
    let white = u32::MAX;
    fill_corners(batch, atlas, [x0 + 2, y0 + 2, x0 + filled, y1 - 2], white);
    fill_corners(batch, atlas, [x0 + 1, y0, x1 - 1, y0 + 1], white);
    fill_corners(batch, atlas, [x0 + 1, y1, x1 - 1, y1 - 1], white);
    fill_corners(batch, atlas, [x0, y0, x0 + 1, y1], white);
    fill_corners(batch, atlas, [x1, y0, x1 - 1, y1], white);
    let text = Text::literal(line);
    let tw = atlas.font.width_text(&text) as i32;
    let text_top = (y0 - 9 - 3) as f32;
    batch.text_styled(
        atlas,
        &text,
        (x_center - tw / 2) as f32,
        text_top,
        white,
        true,
    );
}

/// The startup loading screen: the stage's line and a progress bar, centred
/// like `LevelLoadingScreen`'s text and bar.
pub fn draw_progress(batch: &mut HudBatch, atlas: &HudAtlas, line: &str, progress: f32) {
    let (x_center, y_center) = ((batch.width as i32) / 2, (batch.height as i32) / 2);
    let text_top = y_center - 50;
    let text = Text::literal(line);
    let tw = atlas.font.width_text(&text) as i32;
    batch.text_styled(
        atlas,
        &text,
        (x_center - tw / 2) as f32,
        text_top as f32,
        u32::MAX,
        true,
    );
    let (left, top) = ((x_center - 100) as f32, (text_top + 9 + 3) as f32);
    batch.fill(atlas, left, top, 200.0, 2.0, opaque(0));
    let done = (progress.clamp(0.0, 1.0) * 200.0).round();
    batch.fill(atlas, left, top, done, 2.0, opaque(0x00FF00));
}

/// `ConnectScreen`'s Cancel button corner on a GUI `w` x `h`:
/// (width / 2 - 100, height / 4 + 120 + 12), 200 x 20.
pub fn connect_cancel(w: f32, h: f32) -> (f32, f32) {
    ((w / 2.0).trunc() - 100.0, (h / 4.0).trunc() + 132.0)
}

/// `ConnectScreen.extractRenderState` over the menu background: the status
/// centred at (width / 2, height / 2 - 50) and, while the connection can
/// still be cancelled, Cancel.
pub fn draw_connecting(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    status: &Text,
    cursor: (f32, f32),
    cancel: bool,
) {
    let (w, h) = (batch.width, batch.height);
    crate::ui::menu_background(batch, atlas, 0.0, 0.0, w, h, false);
    let tw = atlas.font.width_text(status);
    let (x, y) = (((w - tw) / 2.0).trunc(), (h / 2.0).trunc() - 50.0);
    batch.text_styled(atlas, status, x, y, u32::MAX, true);
    if cancel {
        let (x, y) = connect_cancel(w, h);
        let hover = crate::ui::hovered(cursor, x, y, 200.0, 20.0);
        let label = Text::translate("gui.cancel", &[]);
        crate::ui::button(batch, atlas, x, y, 200.0, 20.0, &label, true, hover);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_weighs_the_prepared_server_and_the_player_chunks() {
        assert_eq!(progress(0), 10.0 / 59.0);
        assert_eq!(progress(49), 1.0);
        assert_eq!(progress(100), 1.0);
        let eased = smooth(0.0, 1.0);
        assert_eq!(eased, 0.2);
        assert!((smooth(eased, 1.0) - 0.36).abs() < 1e-6);
    }

    #[test]
    fn colours_are_opaque_rgba() {
        assert_eq!(opaque(Status::Full.color()), u32::MAX);
        assert_eq!(opaque(0), 0xFF00_0000);
        assert_eq!(opaque(0x00FF00), crate::hud::rgba(0, 255, 0, 255));
        assert_eq!(
            opaque(Status::Biomes.color()),
            crate::hud::rgba(0x80, 0xB2, 0x52, 255)
        );
        assert_eq!(brand_background(false), LOGO_BACKGROUND_COLOR);
        assert_eq!(brand_background(true), LOGO_BACKGROUND_COLOR_DARK);
    }

    #[test]
    fn the_loading_logo_is_centred_four_by_one() {
        let (x, y, half_width, logo_height) = logo_layout(1280.0, 720.0);
        assert_eq!((x, y, half_width, logo_height), (420, 270, 220, 110));
        assert_eq!(x * 2 + half_width * 2, 1280);
        assert_eq!(y + logo_height / 2, 360);
    }
}
