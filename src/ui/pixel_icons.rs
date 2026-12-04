//! Pixel-Art weder weichfiltern noch um 1,5× skalieren. Die Größe richtet sich
//! im Desktop nach echten Displaypixeln, einschließlich Windows-DPI und UiScale.
//! Im Browser bleibt die logische Größe fest, damit das HUD beim Zoomen stabil ist.
use bevy::{prelude::*, ui::ComputedUiRenderTargetInfo};

const PREFERRED_LOGICAL_SIZE: f32 = 32.0;
const FALLBACK_SOURCE_SIZE: UVec2 = UVec2::new(16, 16);

#[derive(Component)]
pub(super) struct PixelIcon;

fn logical_size(source: UVec2, scale: f32) -> Vec2 {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let source = source.max(UVec2::ONE);
    // Abrunden hält die Icons auch bei 125 % DPI im kompakten HUD. Jeder
    // Quellpixel belegt exakt 1×1, 2×2, 3×3, ... physische Pixel, nie 2,5×2,5.
    let factor = (PREFERRED_LOGICAL_SIZE * scale / source.max_element() as f32)
        .floor()
        .max(1.0);
    source.as_vec2() * factor / scale
}

pub(super) fn resize(
    images: Option<Res<Assets<Image>>>,
    mut icons: Query<(&ImageNode, Option<&ComputedUiRenderTargetInfo>, &mut Node), With<PixelIcon>>,
) {
    for (image, target, mut node) in &mut icons {
        let source = images
            .as_ref()
            .and_then(|images| images.get(&image.image))
            .map(Image::size)
            .unwrap_or(FALLBACK_SOURCE_SIZE);
        let scale = if cfg!(target_arch = "wasm32") {
            1.0
        } else {
            target.map_or(1.0, ComputedUiRenderTargetInfo::scale_factor)
        };
        let size = logical_size(source, scale);
        let (width, height) = (px(size.x), px(size.y));
        if node.width != width || node.height != height {
            node.width = width;
            node.height = height;
            node.min_width = width;
            node.max_width = width;
            node.min_height = height;
            node.max_height = height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_texels_have_integer_sizes_at_common_display_scales() {
        for source in [UVec2::splat(16), UVec2::new(16, 24), UVec2::splat(32)] {
            for scale in [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
                let logical = logical_size(source, scale);
                let factor = logical * scale / source.as_vec2();
                assert!(factor.x >= 1.0);
                assert!((factor.x - factor.x.round()).abs() < 0.0001);
                assert!((factor.x - factor.y).abs() < 0.0001);
            }
        }
        assert_eq!(logical_size(UVec2::splat(16), 1.0), Vec2::splat(32.0));
        assert_eq!(
            logical_size(UVec2::splat(16), 1.25) * 1.25,
            Vec2::splat(32.0)
        );
    }
}
