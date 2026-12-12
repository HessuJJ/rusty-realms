use std::{collections::btree_map::IterMut, io, process::Command};

use crate::{
    player::{self, Player},
    world::{self, World},
};

pub struct Game {
    player: Player,
    world: World,
    running: bool,
}

enum GameCommand {
    Move(String),
    Look,
    Inventory,
    Quit,
    Take(String),
}

impl Game {
    pub fn new_game(player: Player, world: World) -> Self {
        Self {
            player,
            world,
            running: true,
        }
    }

    pub fn print_game_status(&self) {
        println!("\n--- GAME STATUS ---");
        println!("Player health: {}", self.player.player_health());
        println!("Current room: {}", self.player.get_current_room());
        println!("Inventory:");
        for item in self.player.get_inventory() {
            println!(" - {item}");
        }
    }

    pub fn can_move_to(&self, destination: &str) -> bool {
        let current_room = self.player.get_current_room();
        match self.world.get_room(current_room) {
            Some(room) => room.get_exits().contains(&String::from(destination)),
            None => false,
        }
    }

    pub fn move_player(&mut self, move_to: &str) {
        if self.can_move_to(move_to) {
            self.player.move_to_room(move_to);
            println!("\nMoved to {}", move_to.to_string());
        } else {
            println!("Cannot move to {} room!", move_to.to_string());
        }
    }

    pub fn take_item(&mut self, item: &str) {
        let removed = match self.world.get_room_mut(self.player.get_current_room()) {
            Some(room) => room.remove_item(item),
            None => false,
        };
        if removed {
            self.player.add_items(vec![item.to_string()]);
            println!("\nItem {item} is now in inventory.")
        } else {
            println!("\nItem was not found!")
        }
    }

    pub fn handle_command(&mut self, command: GameCommand) {
        match command {
            GameCommand::Move(destination) => {
                self.move_player(&destination);
            }
            GameCommand::Look => match self.world.get_room(self.player.get_current_room()) {
                Some(room) => {
                    println!("--- {} ---", room.get_room_name());
                    println!("{}", room.get_room_description());
                    println!("\nItems:");
                    for item in room.get_items() {
                        println!("- {item}");
                    }
                    println!("\nExits:");
                    for exit in room.get_exits() {
                        println!("-{exit}")
                    }
                }
                None => println!("No room was found"),
            },
            GameCommand::Inventory => {
                println!("--- INVENTORY ---");
                if self.player.get_inventory().is_empty() {
                    println!("There is nothing in inventory")
                } else {
                    for item in self.player.get_inventory() {
                        println!("- {item}")
                    }
                }
            }
            GameCommand::Quit => {
                println!("Quitting game");
                self.running = false;
            }
            GameCommand::Take(item) => {
                self.take_item(&item);
            }
        }
    }
    fn is_running(&self) -> bool {
        self.running
    }

    pub fn run(&mut self) {
        while self.is_running() {
            self.print_game_status();

            println!("\nEnter command:");
            let mut input = String::new();
            let result = io::stdin().read_line(&mut input);
            match result {
                Ok(_) => {
                    let command = input.trim().to_ascii_lowercase();
                    let mut parts = command.split_whitespace();
                    let action = parts.next();
                    let direction = parts.next();
                    match action {
                        Some("look") => self.handle_command(GameCommand::Look),
                        Some("inventory") => self.handle_command(GameCommand::Inventory),
                        Some("quit") => self.handle_command(GameCommand::Quit),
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
                                self.handle_command(GameCommand::Move(destination.to_string()))
                            }
                            None => println!("Please enter correct destination!"),
                        },
                        _ => println!("Unknow command!"),
                    }
                }
                Err(error) => println!("Wrong input: {error}"),
            }
        }
    }
}
