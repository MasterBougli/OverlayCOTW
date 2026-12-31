use super::{Filter, imgui};
use cotw_overlay::Settings;
use imgui::DrawListMut;

pub(super) fn icon(
    draw: &DrawListMut<'_>,
    f: Filter,
    [x, y]: [f32; 2],
    s: f32,
    settings: &Settings,
) {
    let rgb = match f {
        Filter::GreatOne => settings.gold,
        Filter::SuperRare => settings.red,
        _ => f.color(),
    };
    let a = settings.opacity as f32 / 255.;
    let [r, g, b] = rgb.map(|c| c as f32 / 255.);
    let color = [r, g, b, a];
    let dark = [0.06, 0.09, 0.10, a];
    let p = |i: f32, j: f32| [x + i * s, y + j * s];
    let line = |u, v, c, t: f32| draw.add_line(u, v, c).thickness(t * s).build();
    let tri = |u, v, w| draw.add_triangle(u, v, w, color).filled(true).build();
    match f {
        Filter::Diamond => {
            tri(p(-11., -3.), p(0., 10.), p(11., -3.));
            draw.add_rect(p(-6., -9.), p(6., -3.), color)
                .filled(true)
                .build();
            for d in [-1., 1.] {
                tri(p(6. * d, -9.), p(6. * d, -3.), p(11. * d, -3.));
                line(p(0., 9.), p(4. * d, -3.), dark, 1.3);
                line(p(4. * d, -3.), p(1. * d, -9.), dark, 1.3);
            }
            line(p(-10., -3.), p(10., -3.), dark, 1.3);
        }
        Filter::GreatOne => {
            for d in [-1., 1.] {
                tri(p(10. * d, -7.), p(7. * d, 5.), p(0., 5.));
            }
            tri(p(0., -10.), p(-7., 5.), p(7., 5.));
            line(p(-7., 8.), p(7., 8.), color, 2.);
        }
        Filter::SuperRare => {
            let point = |i: u32| {
                let angle = std::f32::consts::TAU * i as f32 / 10.;
                let radius = if i.is_multiple_of(2) { 11. } else { 5. };
                p(angle.sin() * radius, -angle.cos() * radius)
            };
            for i in (0..10).step_by(2) {
                tri(point(i), point(i + 1), point((i + 9) % 10));
            }
            draw.add_circle([x, y], 4.7 * s, color).filled(true).build();
        }
        Filter::Gold | Filter::Silver | Filter::Bronze => {
            for d in [-1., 1.] {
                line(p(6. * d, -10.), p(1. * d, -2.), color, 4.);
            }
            draw.add_circle(p(0., 3.), 7. * s, color)
                .filled(true)
                .build();
            draw.add_circle(p(0., 3.), 4.7 * s, dark)
                .thickness(s)
                .build();
        }
        _ => {
            draw.add_circle(p(0., 4.), 5.6 * s, color)
                .filled(true)
                .build();
            for d in [-1., 1.] {
                draw.add_circle(p(d * 3.1, -6.), 2.7 * s, color)
                    .filled(true)
                    .build();
                draw.add_circle(p(d * 8., -1.), 2.4 * s, color)
                    .filled(true)
                    .build();
            }
        }
    }
}
