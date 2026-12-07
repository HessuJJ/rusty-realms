pub struct Player {
    name: String,
    health: u32,
    inventory: Vec<String>,
}

// implement player with functions
impl Player {
    fn new_player(name: &str) -> Self {
        Self {
            name: String::from(name),
            health: 100,
            inventory: Vec::new(),
        }
    }

    // player takes damage and health is reduced to min 0
    fn player_takes_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }

    //player gets healed and health is increased to max 100
    fn player_heals(&mut self, heal: u32) {
        self.health = self.health.saturating_add(heal).min(100);
    }

    // add items from vector to inventory vector
    fn add_items(&mut self, items: Vec<String>) {
        self.inventory.extend(items);
    }

    //check if player alive = true, false if not
    fn player_is_alive(&self) -> bool {
        self.health > 0
    }
}
