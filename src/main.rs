mod combat;
mod game;
mod player;
mod ui;
mod world;

use game::Game;
use world::Room;
use world::World;

use crate::combat::Enemy;
use crate::player::Player;
// Ohjelman käynnistys
fn main() {
    //create player
    let player1 = Player::new_player("player");

    //create enemies
    let goblin = Enemy::new_enemy("goblin", 25, 5);
    let orc = Enemy::new_enemy("orc", 45, 10);
    let skeleton_warrior = Enemy::new_enemy("skeleton warrior", 40, 8);
    let cave_troll = Enemy::new_enemy("cave troll", 70, 12);
    let dark_knight = Enemy::new_enemy("dark knight", 100, 15);

    //create rooms
    let lobby = Room::new_room("lobby", "This is the start.", None);
    let hallway = Room::new_room("hallway", "Hallway with many exits.", Some(goblin));
    let library = Room::new_room("library", "There's some books in here", Some(orc));
    let prison = Room::new_room(
        "prison",
        "Someone or something is locked up in here.",
        Some(skeleton_warrior),
    );
    let crystal_cave = Room::new_room(
        "crystal cave",
        "An damp cave with glowing crystals.",
        Some(cave_troll),
    );
    let treasure_room = Room::new_room(
        "treasure room",
        "Someone is guarding the treasure.",
        Some(dark_knight),
    );

    //create world
    let mut world1 = World::create_world();
    world1.add_room(lobby);
    world1.add_room(hallway);
    world1.add_room(library);
    world1.add_room(prison);
    world1.add_room(crystal_cave);
    world1.add_room(treasure_room);

    //add items to world rooms
    match world1.get_room_mut("lobby") {
        Some(room) => {
            room.add_item("health potion");
        }
        None => println!("No room was found"),
    }

    match world1.get_room_mut("hallway") {
        Some(room) => {
            room.add_item("iron sword");
        }
        None => println!("No room was found"),
    }

    match world1.get_room_mut("library") {
        Some(room) => {
            room.add_item("old book");
            room.add_item("magic scroll");
        }
        None => println!("No room was found"),
    }

    match world1.get_room_mut("prison") {
        Some(room) => {
            room.add_item("health potion");
        }
        None => println!("No room was found"),
    }

    match world1.get_room_mut("crystal cave") {
        Some(room) => {
            room.add_item("health potion");
        }
        None => println!("No room was found"),
    }

    match world1.get_room_mut("treasure room") {
        Some(room) => {
            room.add_item("legendary treasure");
        }
        None => println!("No room was found"),
    }

    //connect rooms to each other
    world1.connect_rooms("lobby", "hallway");
    world1.connect_rooms("hallway", "library");
    world1.connect_rooms("hallway", "prison");
    world1.connect_rooms("hallway", "crystal cave");
    world1.connect_rooms("crystal cave", "treasure room");

    //create game
    let mut game1 = Game::new_game(player1, world1);

    //run game loop
    game1.run();
}
