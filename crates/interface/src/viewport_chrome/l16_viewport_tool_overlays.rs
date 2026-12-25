use melyth_interface_draw::draw_list::{DrawItem, DrawList, LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_screen_values::l16_ui_tools::{L16ViewportTool, L16ViewportToolsViewState};
use melyth_engine_session::l16_tool_reads::SurfaceFindingKind;

fn push_marker_box(draw: &mut DrawList, x: f32, y: f32, size: f32, colour: Rgba) {
    let half = size * 0.5;
    draw.items.push(DrawItem::RoundBox(RoundBox {
        rect: PointRect { x: x - half, y: y - half, width: size, height: size },
        radius_points: 2.0,
        corners: RoundedCorners::ALL,
        fill_top: colour,
        fill_bottom: colour,
        outline: Rgba { red: 1.0, green: 1.0, blue: 1.0, alpha: 0.9 },
        emboss: None,
    }));
}

fn push_line(draw: &mut DrawList, from: [f32; 2], to: [f32; 2], width_points: f32, colour: Rgba) {
    draw.items.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: from[0], y: from[1] },
        to: RegionPoint { x: to[0], y: to[1] },
        width_points,
        colour,
    }));
}

pub fn draw_viewport_tool_overlays(state: &L16ViewportToolsViewState, viewport_rect: PointRect, draw: &mut DrawList) {
    for finding in &state.surface_findings {
        if finding.fixed {
            continue;
        }

        let colour = match finding.kind {
            SurfaceFindingKind::Bump | SurfaceFindingKind::Shelf => {
                Rgba { red: 0.96, green: 0.36, blue: 0.24, alpha: 0.9 }
            }
            SurfaceFindingKind::Dent => Rgba { red: 0.25, green: 0.62, blue: 0.96, alpha: 0.9 },
            SurfaceFindingKind::SelfIntersection => Rgba { red: 0.98, green: 0.16, blue: 0.32, alpha: 0.95 },
            SurfaceFindingKind::Asymmetry => Rgba { red: 0.96, green: 0.78, blue: 0.18, alpha: 0.9 },
        };
        let sx = viewport_rect.x + finding.position[0];
        let sy = viewport_rect.y + finding.position[1];

        push_marker_box(draw, sx, sy, 8.0, colour);
    }

    for found in &state.similar_matches {
        let colour = Rgba { red: 0.2, green: 0.85, blue: 0.75, alpha: 0.9 };

        push_marker_box(draw, viewport_rect.x + found.position[0], viewport_rect.y + found.position[1], 14.0, colour);
    }

    for glyph in &state.constraint_glyphs {
        let ax = viewport_rect.x + glyph.anchor_a[0];
        let ay = viewport_rect.y + glyph.anchor_a[1];
        let bx = viewport_rect.x + glyph.anchor_b[0];
        let by = viewport_rect.y + glyph.anchor_b[1];

        push_line(draw, [ax, ay], [bx, by], 1.5, Rgba { red: 0.25, green: 0.85, blue: 0.65, alpha: 0.85 });
        push_marker_box(
            draw,
            (ax + bx) * 0.5,
            (ay + by) * 0.5,
            6.0,
            Rgba { red: 0.25, green: 0.85, blue: 0.65, alpha: 0.95 },
        );
    }

    for [left, top, right, bottom] in &state.version_change_boxes {
        let colour = Rgba { red: 1.0, green: 0.42, blue: 0.62, alpha: 0.85 };
        let corners = [[*left, *top], [*right, *top], [*right, *bottom], [*left, *bottom]]
            .map(|[x, y]| [viewport_rect.x + x, viewport_rect.y + y]);

        for (index, from) in corners.iter().enumerate() {
            push_line(draw, *from, corners[(index + 1) % 4], 1.5, colour);
        }
    }

    for [from_x, from_y, to_x, to_y] in &state.cut_away_lines {
        let colour = Rgba { red: 0.55, green: 0.85, blue: 1.0, alpha: 0.7 };

        push_line(
            draw,
            [viewport_rect.x + from_x, viewport_rect.y + from_y],
            [viewport_rect.x + to_x, viewport_rect.y + to_y],
            1.0,
            colour,
        );
    }

    for marker in &state.prop_drag_markers {
        let colour = Rgba { red: 0.98, green: 0.7, blue: 0.3, alpha: 0.9 };

        push_marker_box(draw, viewport_rect.x + marker[0], viewport_rect.y + marker[1], 10.0, colour);
    }

    for suggestion in &state.sculpt_suggestions {
        let colour = Rgba { red: 0.75, green: 0.88, blue: 1.0, alpha: 0.15 + 0.3 * suggestion.confidence };

        for pair in suggestion.stroke_points.windows(2) {
            let from = [viewport_rect.x + pair[0][0], viewport_rect.y + pair[0][1]];
            let to = [viewport_rect.x + pair[1][0], viewport_rect.y + pair[1][1]];

            push_line(draw, from, to, 2.0, colour);
        }
    }

    if state.active_tool == L16ViewportTool::AlignmentGuides {
        let cx = viewport_rect.x + viewport_rect.width * 0.5;
        let cy = viewport_rect.y + viewport_rect.height * 0.5;

        for &angle_deg in &state.alignment_guides.angles_deg {
            let rad = angle_deg.to_radians();
            let len = 120.0;

            push_line(
                draw,
                [cx - rad.cos() * len, cy - rad.sin() * len],
                [cx + rad.cos() * len, cy + rad.sin() * len],
                1.0,
                Rgba { red: 0.4, green: 0.8, blue: 1.0, alpha: 0.5 },
            );
        }
    }

    if state.active_tool == L16ViewportTool::HdriSunHandle {
        let az = state.hdri_sun_azimuth_deg.to_radians();
        let el = state.hdri_sun_elevation_deg.to_radians();
        let sx = viewport_rect.x + viewport_rect.width * 0.5 + az.sin() * el.cos() * 90.0;
        let sy = viewport_rect.y + viewport_rect.height * 0.5 - el.sin() * 90.0;

        push_marker_box(draw, sx, sy, 12.0, Rgba { red: 1.0, green: 0.86, blue: 0.22, alpha: 1.0 });
    }

    for joint in &state.pose_frame_joints {
        let colour = match (joint.flipped, joint.depth_sign < 0.0) {
            (true, _) => Rgba { red: 0.98, green: 0.62, blue: 0.16, alpha: 1.0 },
            (false, true) => Rgba { red: 0.25, green: 0.62, blue: 0.96, alpha: 0.95 },
            (false, false) => Rgba { red: 0.3, green: 0.85, blue: 0.45, alpha: 0.95 },
        };

        push_marker_box(
            draw,
            viewport_rect.x + joint.position_px[0],
            viewport_rect.y + joint.position_px[1],
            9.0,
            colour,
        );
    }

    if let Some(warning) = &state.two_suns_warning {
        push_marker_box(
            draw,
            viewport_rect.x + viewport_rect.width - 14.0,
            viewport_rect.y + 14.0,
            12.0 + warning.angle_deg.clamp(0.0, 180.0) / 30.0,
            Rgba { red: 0.98, green: 0.26, blue: 0.2, alpha: 1.0 },
        );
    }

    if state.touch_box_visible {
        let cx = viewport_rect.x + viewport_rect.width * 0.5;
        let cy = viewport_rect.y + viewport_rect.height * 0.5;
        let half_box = 48.0;
        let col = Rgba { red: 0.9, green: 0.92, blue: 0.98, alpha: 0.75 };

        push_line(draw, [cx - half_box, cy - half_box], [cx + half_box, cy - half_box], 1.5, col);
        push_line(draw, [cx + half_box, cy - half_box], [cx + half_box, cy + half_box], 1.5, col);
        push_line(draw, [cx + half_box, cy + half_box], [cx - half_box, cy + half_box], 1.5, col);
        push_line(draw, [cx - half_box, cy + half_box], [cx - half_box, cy - half_box], 1.5, col);
    }
}
