use horizon_mod_sdk::{Mod, Registration, game, render};

struct ArmorHud {
    /// o que esta desenhado: (item, durabilidade restante em %, x, y)
    shown: Vec<(String, u32, i32, i32)>,
}

impl Mod for ArmorHud {
    fn init() -> Result<(Self, Registration), String> {
        Ok((ArmorHud { shown: Vec::new() }, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        let (width, height) = render::gui_size();
        let stacks = game::stacks();
        // a esquerda da barra, deixando espaco para a segunda mao
        let start = width / 2.0 - 91.0 - 32.0 - 4.0 * 20.0;
        let y = height - 19.0;

        let mut now = Vec::new();
        // capacete, peitoral, calca, botas
        for (column, slot) in [39u32, 38, 37, 36].into_iter().enumerate() {
            if let Some(s) = stacks.iter().find(|s| s.slot == slot) {
                let left = if s.max_damage == 0 {
                    100
                } else {
                    s.max_damage.saturating_sub(s.damage) * 100 / s.max_damage
                };
                let x = start + column as f32 * 20.0;
                now.push((s.id.clone(), left, x as i32, y as i32));
            }
        }
        if now == self.shown {
            return;
        }

        let mut shapes = Vec::new();
        for (id, left, x, y) in &now {
            let (x, y) = (*x as f32, *y as f32);
            let color = match *left {
                51.. => 0x55FF55,
                21..=50 => 0xFFFF55,
                _ => 0xFF5555,
            };
            shapes.push(render::Shape::Item(render::ItemShape {
                item: id.clone(),
                at: render::Point { x, y },
                scale: 1.0,
            }));
            shapes.push(render::Shape::Text(render::TextShape {
                text: format!("{left}%"),
                at: render::Point { x: x + 8.0, y: y - 8.0 },
                color,
                centered: true,
                shadow: true,
            }));
        }
        render::set_hud(&shapes);
        self.shown = now;
    }
}

horizon_mod_sdk::export_mod!(ArmorHud);
