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
