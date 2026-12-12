pub struct Enemy {
    name: String,
    health: u32,
    attack: u32,
}

impl Enemy {
    pub fn new_enemy(name: &str, health: u32, attack: u32) -> Self {
        Self {
            name: String::from(name),
            health: health,
            attack: attack,
        }
    }

    pub fn enemy_takes_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }

    pub fn enemy_is_alive(&self) -> bool {
        self.health > 0
    }

    pub fn get_attack_power(&self) -> u32 {
        self.attack
    }

    pub fn get_health(&self) -> u32 {
        self.health
    }
}

pub fn player_attack(enemy: &mut Enemy, damage: u32) {
    enemy.enemy_takes_damage(damage);
    if enemy.enemy_is_alive() {
        println!("Enemy takes {damage} points of damage!")
    } else {
        println!(
            "Enemy takes {damage} points of damage and {} was defeated!",
            enemy.name
        );
    }
}
