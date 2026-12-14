pub struct Player {
    name: String,
    health: u32,
    inventory: Vec<String>,
    current_room: String,
    attack: u32,
}

// implement player with functions
impl Player {
    pub fn new_player(name: &str) -> Self {
        Self {
            name: String::from(name),
            health: 100,
            inventory: Vec::new(),
            current_room: String::from("lobby"),
            attack: 10,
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

    //get current room where player is
    pub fn get_current_room(&self) -> &str {
        &self.current_room
    }

    //move player to given room
    pub fn move_to_room(&mut self, new_room: &str) {
        self.current_room = String::from(new_room);
    }

    //get player health
    pub fn player_health(&self) -> u32 {
        self.health
    }

    //get player inventory
    pub fn get_inventory(&self) -> &[String] {
        &self.inventory
    }

    //get player attack power
    pub fn get_attack_power(&self) -> u32 {
        self.attack
    }

    //increase attack power
    pub fn increase_attack(&mut self, amount: u32) {
        self.attack = self.attack.saturating_add(amount);
        println!(
            "Player attack was increased by {amount} amount and attack power is now {}!",
            self.attack
        );
    }

    //remove item from player inventory
    pub fn remove_item(&mut self, item: &str) -> bool {
        if let Some(index) = self.inventory.iter().position(|r| r == item) {
            self.inventory.remove(index);
            true
        } else {
            false
        }
    }
}
