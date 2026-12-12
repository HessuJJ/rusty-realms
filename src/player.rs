pub struct Player {
    name: String,
    health: u32,
    inventory: Vec<String>,
    current_room: String,
}

// implement player with functions
impl Player {
    pub fn new_player(name: &str) -> Self {
        Self {
            name: String::from(name),
            health: 100,
            inventory: Vec::new(),
            current_room: String::from("Lobby"),
        }
    }

    // player takes damage and health is reduced to min 0
    pub fn player_takes_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }

    //player gets healed and health is increased to max 100
    pub fn player_heals(&mut self, heal: u32) {
        self.health = self.health.saturating_add(heal).min(100);
    }

    // add items from vector to inventory vector
    pub fn add_items(&mut self, items: Vec<String>) {
        self.inventory.extend(items);
    }

    //check if player alive = true, false if not
    pub fn player_is_alive(&self) -> bool {
        self.health > 0
    }

    pub fn get_current_room(&self) -> &str {
        &self.current_room
    }

    pub fn move_to_room(&mut self, new_room: &str) {
        self.current_room = String::from(new_room);
    }

    pub fn player_health(&self) -> u32 {
        self.health
    }

    pub fn get_inventory(&self) -> &[String] {
        &self.inventory
    }
}
