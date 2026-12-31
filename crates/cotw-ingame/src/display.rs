use super::{Config, Snapshot, icons::icon, imgui};
fn card_origin([w, h]: [f32; 2], width: f32, height: f32, bar: Option<[f32; 4]>) -> [f32; 2] {
    let x = (w - width - w * 0.02).max(0.);
    let mut y = h * 0.36;
    if let Some([left, top, right, bottom]) = bar
        && left < x + width
        && right > x
        && top < y + height + 6.
        && bottom + 6. > y
    {
        y = if bottom + 6. + height <= h {
            bottom + 6.
        } else {
            top - height - 6.
        };
    }
    [x, y.clamp(0., (h - height).max(0.))]
}

pub(super) fn overlay(ui: &imgui::Ui, config: &Config, state: &Snapshot) {
    let s = &config.overlay;
    let [w, h] = ui.io().display_size;
    if w < 1. || h < 1. {
        return;
    }
    let draw = ui.get_background_draw_list();
    let a = s.opacity as f32 / 255.;
    let white = [0.96, 0.97, 0.96, a];
    let gold = [0.99, 0.81, 0.38, a];
    let panel = |x, y, width, height| {
        draw.add_rect(
            [x, y],
            [x + width, y + height],
            [0.036, 0.055, 0.058, a * 0.88],
        )
        .filled(true)
        .rounding(7.)
        .build()
    };
    let mut bar = None;
    if s.enabled {
        let counters = &state.counters;
        let message = if state.total.is_none() {
            state.status.as_str()
        } else {
            "Aucune correspondance"
        };
        let label_width = |text: &str| ui.calc_text_size(text)[0];
        let n = counters.len() as f32;
        let labels = counters.iter().map(|c| label_width(&c.label)).sum::<f32>();
        let room = (w - 48.).max(1.);
        let scale = ((room - 8. - labels) / (42. * n.max(1.))).clamp(0.45, 1.);
        let width = if counters.is_empty() {
            label_width(message) + 24.
        } else {
            8. + labels + 42. * scale * n
        };
        let width = width.ceil().min(w);
        let height = 38.;
        let [x, y] =
            cotw_overlay::position([0, 0, w as i32, h as i32], [width as u32, height as u32], s)
                .map(|p| p as f32);
        bar = Some([x, y, x + width, y + height]);
        panel(x, y, width, height);
        if counters.is_empty() {
            draw.add_text([x + 12., y + 10.], gold, message);
        }
        let mut left = x + 4.;
        for (i, c) in counters.iter().enumerate() {
            if i > 0 {
                draw.add_line([left, y + 9.], [left, y + 29.], [1., 1., 1., 0.17 * a])
                    .build();
            }
            icon(&draw, c.category, [left + 18. * scale, y + 19.], scale, s);
            draw.add_text([left + 33. * scale, y + 10.], white, &c.label);
            left += 42. * scale + label_width(&c.label);
        }
    }
    if config.show_target_info
        && let Some(lines) = &state.target
    {
        let width = (w * 0.255).clamp(344., 420.).min(w);
        let height = 16. + 22. * lines.len() as f32;
        let [x, y] = card_origin([w, h], width, height, bar);
        panel(x, y, width, height);
        draw.add_line([x + 2., y + 8.], [x + 2., y + height - 8.], gold)
            .thickness(3.)
            .build();
        for (i, line) in lines.iter().enumerate() {
            let pos = [x + 14., y + 8. + i as f32 * 22.];
            let color = if i == 0 { gold } else { white };
            if ui.calc_text_size(line)[0] <= width - 24. {
                draw.add_text(pos, color, line);
            } else {
                let mut end = line.len();
                while end > 0 && ui.calc_text_size(&line[..end])[0] > width - 42. {
                    end = line[..end].char_indices().next_back().map_or(0, |(i, _)| i);
                }
                draw.add_text(pos, color, format!("{}…", &line[..end]));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn card_stays_on_right_below_spotting_panel_and_avoids_counters() {
        for [w, h] in [[1024., 576.], [1280., 720.], [1920., 1080.], [3440., 1440.]] {
            let [x, y] = card_origin([w, h], 344., 104., None);
            assert!(x > w * 0.6 && x + 344. <= w && y >= h * 0.35 && y + 104. <= h);
            let [_, moved] = card_origin([w, h], 344., 104., Some([x, y + 4., w, y + 42.]));
            assert!(moved >= y + 48. && moved + 104. <= h);
        }
    }
}
