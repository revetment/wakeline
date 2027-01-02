// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use crate::canvas::{Canvas, Rect};
use crate::material::{material_for, Layer, RenderingBudget, SurfaceRequest};
use crate::squircle::Squircle;
use crate::text::{Family, Weight};
use crate::theme::{Rgba, ThemeTokens};

pub(crate) fn panel(
    canvas: &mut Canvas,
    rect: Rect,
    radius: i32,
    theme: &ThemeTokens,
    look: crate::material::LookPreference,
) {
    let request = SurfaceRequest {
        layer: Layer::Floating,
        dark: theme.is_dark,
        parent: None,
        preference: look,
        budget: RenderingBudget::DEFAULT,
        pixel_area: (rect.w * rect.h) as f32,
        solid_fill: if theme.is_dark {
            theme.raised
        } else {
            theme.surface
        },
        border: theme.border,
    };
    let material = material_for(request);
    let smoothing = Squircle::from_radius(radius as f32);
    match material.glass {
        Some(recipe) => {
            let params = crate::glass::GlassParams::from_recipe(&recipe, theme.is_dark);
            canvas.soft_shadow(rect, radius, 22, 1.0);
            crate::glass::paint_glass(canvas, rect, radius, &params, None);
            canvas.stroke_squircle(
                rect,
                radius,
                smoothing,
                Rgba::new(255, 255, 255, recipe.edge_highlight / 3),
            );
        }
        None => {
            canvas.fill_squircle(rect, radius, smoothing, material.solid_fill);
            canvas.stroke_squircle(rect, radius, smoothing, material.border);
        }
    }
}

pub(crate) fn label(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    text: &str,
    color: Rgba,
    family: Family,
    weight: Weight,
    px: f32,
) -> f32 {
    let clip = Rect::new(0, 0, canvas.width() as i32, canvas.height() as i32);
    canvas.draw_styled(x, y, text, color, family, weight, px, clip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_band_draws_a_label_at_the_final_size() {
        let mut canvas = Canvas::at_device_scale(200, 80, 2, Rgba::rgb(0, 0, 0));
        label(
            &mut canvas,
            8.0,
            8.0,
            "Events",
            Rgba::rgb(255, 255, 255),
            Family::Ui,
            Weight::Medium,
            21.0,
        );
        let lit = canvas.pixels().iter().filter(|&&p| p != 0).count();
        assert!(lit > 60, "expected glyph pixels, found {lit}");
    }
}
