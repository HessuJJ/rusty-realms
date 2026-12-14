use crate::{combat::start_combat, player::Player, ui::print_help, world::World};
use std::io;

pub struct Game {
    player: Player,
    world: World,
    running: bool,
    won: bool,
}

enum GameCommand {
    Move(String),
    Look,
    Inventory,
    Quit,
    Take(String),
    Attack,
    Use(String),
    Help,
}

//implement game with new game function
impl Game {
    pub fn new_game(player: Player, world: World) -> Self {
        Self {
            player,
            world,
            running: true,
            won: false,
        }
    }

    //print current game status
    pub fn print_game_status(&self) {
        println!("\n--- GAME STATUS ---");
        println!("Player health: {}", self.player.player_health());
        println!("Current room: {}", self.player.get_current_room());
        println!("Inventory:");
        for item in self.player.get_inventory() {
            println!(" - {item}");
        }
    }

    //check if moving between rooms is possible (rooms are connected and exists)
    pub fn can_move_to(&self, destination: &str) -> bool {
        let current_room = self.player.get_current_room();
        match self.world.get_room(current_room) {
            Some(room) => match room.get_enemy() {
                Some(enemy) => {
                    if enemy.enemy_is_alive() {
                        println!("\nCannot move enemy is not defeated!");
                        false
                    } else {
                        room.get_exits().iter().any(|exit| exit == destination)
                    }
                }
                None => room.get_exits().iter().any(|exit| exit == destination),
            },

            None => false,
        }
    }

    //function to move between rooms
    pub fn move_player(&mut self, move_to: &str) {
        if self.can_move_to(move_to) {
            self.player.move_to_room(move_to);
            println!("\nMoved to {}", move_to.to_string());
        } else {
            println!("Cannot move to {} room!", move_to.to_string());
        }
    }

    //function to taking item from room to players inventory
    pub fn take_item(&mut self, item: &str) {
        let removed = match self.world.get_room_mut(self.player.get_current_room()) {
            Some(room) => room.remove_item(item),
            None => false,
        };
        if removed {
            self.player.add_items(vec![item.to_string()]);
            println!("\nItem {item} is now in inventory.");
            if item == "iron sword" {
                self.player.increase_attack(5);
            }
        } else {
            println!("\nItem was not found!")
        }
    }

    //function use given item, also "old book" is used strait in this function
    fn use_item(&mut self, item: &str) {
        if !self.player.get_inventory().iter().any(|i| i == item) {
            println!("Item was not found.");
            return;
        }

        match item {
            "health potion" => self.use_health_potion(item),
            "magic scroll" => self.use_magic_scroll(item),
            "old book" => {
                println!("treasure room can be found after crystal cave.");
            }
            _ => println!("This item cannot be used."),
        }
    }

    //function to use health potion
    fn use_health_potion(&mut self, item: &str) {
        if self.player.player_health() < 100 {
            self.player.player_heals(100);
            self.player.remove_item(&item);
        } else if self.player.player_health() == 100 {
            println!("Player health already full!");
        }
    }

    //function to use magic scroll
    fn use_magic_scroll(&mut self, item: &str) {
        let current_room = self.player.get_current_room();
        match self.world.get_room_mut(current_room) {
            Some(room) => {
                let is_treasure_room = room.get_room_name() == "treasure room";
                if let Some(enemy) = room.get_enemy_mut() {
                    let damage: u32 = 25;
                    if !enemy.enemy_is_alive() {
                        println!("Enemy has already been defeated!");
                    } else {
                        enemy.enemy_takes_damage(damage);
                        self.player.remove_item(&item);
                        if !enemy.enemy_is_alive() {
                            println!(
                                "Enemy takes {damage} points of damage and {} was defeated!",
                                enemy.get_enemy_name()
                            );

                            if is_treasure_room {
                                self.won = true;
                            }
                        }
                    }
                }
            }
            None => println!("No room was found"),
        }
    }

    //function to look whats in the room
    fn look(&self) {
        match self.world.get_room(self.player.get_current_room()) {
            Some(room) => {
                println!("\n--- {} ---", room.get_room_name());
                println!("{}", room.get_room_description());
                println!("\nItems:");
                for item in room.get_items() {
                    println!("- {item}");
                }
                println!("\nExits:");
                for exit in room.get_exits() {
                    println!("-{exit}")
                }
                match room.get_enemy() {
                    Some(enemy) => {
                        println!("\n --- ENEMY ---");
                        println!("-name: {}", enemy.get_enemy_name());
                        println!("-health: {}", enemy.get_health());
                    }
                    None => println!("\nThere is no enemies here!"),
                }
            }
            None => println!("No room was found"),
        }
    }

    //function to show player inventory
    fn show_inventory(&self) {
        println!("--- INVENTORY ---");
        if self.player.get_inventory().is_empty() {
            println!("There is nothing in inventory")
        } else {
            for item in self.player.get_inventory() {
                println!("- {item}")
            }
        }
    }

    //function to attack enemy inside the room
    fn attack_enemy(&mut self) {
        let current_room = self.player.get_current_room();
        match self.world.get_room_mut(current_room) {
            Some(room) => {
                if let Some(enemy) = &mut room.get_enemy_mut() {
                    if enemy.enemy_is_alive() {
                        start_combat(&mut self.player, enemy);
                    } else {
                        println!("Enemy has already been defeated!");
                    }
                    if !enemy.enemy_is_alive() && room.get_room_name() == "treasure room" {
                        self.won = true
                    }
                } else {
                    println!("There is no enemy in this room!")
                }
            }
            None => println!("No room was found"),
        }
    }

    //function to handle given commands and connecting them with correct function
    fn handle_command(&mut self, command: GameCommand) {
        match command {
            GameCommand::Move(destination) => {
                self.move_player(&destination);
            }
            GameCommand::Look => {
                self.look();
            }
            GameCommand::Inventory => {
                self.show_inventory();
            }
            GameCommand::Quit => {
                println!("Quitting game");
                self.running = false;
            }
            GameCommand::Take(item) => {
                self.take_item(&item);
            }
            GameCommand::Attack => {
                self.attack_enemy();
            }
            GameCommand::Use(item) => {
                self.use_item(&item);
            }
            GameCommand::Help => {
                print_help();
            }
        }
    }

    //function to keep game running until self.running is false
    fn is_running(&self) -> bool {
        self.running
    }

    //function with running loop
    pub fn run(&mut self) {
        print_help();
        while self.is_running() && self.player.player_is_alive() && !self.won {
            self.print_game_status();

            println!("\nEnter command:");

            //take input
            let mut input = String::new();
            let result = io::stdin().read_line(&mut input);

            // match given input and connecting it to handle_command
            match result {
                Ok(0) => {
                    println!("Input closed. Quitting game.");
                    self.running = false;
                }
                Ok(_) => {
                    let command = input.trim().to_ascii_lowercase();
                    let mut parts = command.split_whitespace();
                    let action = parts.next();
                    let direction = parts.next();
                    match action {
                        Some("look") => self.handle_command(GameCommand::Look),
                        Some("inventory") => self.handle_command(GameCommand::Inventory),
                        Some("quit") => self.handle_command(GameCommand::Quit),
                        Some("attack") => self.handle_command(GameCommand::Attack),
                        Some("help") => self.handle_command(GameCommand::Help),
                        Some("use") => match direction {
                            Some(item) => {
                                let item = std::iter::once(item)
                                    .chain(parts)
                                    .collect::<Vec<&str>>()
                                    .join(" ");
                                self.handle_command(GameCommand::Use(item.to_string()));
                            }
                            None => println!("\nItem was not found!"),
                        },
                        Some("take") => match direction {
                            Some(item) => {
                                let item = std::iter::once(item)
                                    .chain(parts)
                                    .collect::<Vec<&str>>()
                                    .join(" ");
                                self.handle_command(GameCommand::Take(item.to_string()));
                            }
                            None => println!("\nItem was not found!"),
                        },
                        Some("move") => match direction {
                            Some(destination) => {
                                let destination = std::iter::once(destination)
                                    .chain(parts)
                                    .collect::<Vec<&str>>()
                                    .join(" ");
                                self.handle_command(GameCommand::Move(destination.to_string()))
                            }
                            None => println!("Please enter correct destination!"),
                        },
                        _ => println!("Unknown command!"),
                    }
                }
                Err(error) => {
                    println!("Wrong input: {error}");
                    self.running = false;
                }
            }
        }

        //if player dies game ends
        if !self.player.player_is_alive() {
            println!("\nGAME OVER! Player was defeated!");
            println!("\n to quit the game write quit");
        }

        //if last enemy is won the game is won
        if self.won {
            println!("\nCONGRATULATIONS! You won the game!");
            println!("\n to quit the game write quit");
        }

        //while loop for game ending
        while self.is_running() && (!self.player.player_is_alive() || self.won) {
            println!("\nEnter command:");

            //take input
            let mut input = String::new();
            let result = io::stdin().read_line(&mut input);

            // match given input and connecting it to handle_command
            match result {
                Ok(0) => {
                    println!("Input closed. Quitting game.");
                    self.running = false;
                }
                Ok(_) => {
                    let command = input.trim().to_ascii_lowercase();
                    let mut parts = command.split_whitespace();
                    let action = parts.next();
                    match action {
                        Some("quit") => self.handle_command(GameCommand::Quit),
                        _ => println!("Unknown command!"),
                    }
                }
                Err(error) => {
                    println!("Wrong input: {error}");
                    self.running = false;
                }
            }
        }
    }
}
