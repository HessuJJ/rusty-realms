mod combat;
mod game;
mod player;
mod ui;
mod world;

use game::Game;
use world::Room;
use world::World;

use crate::player::Player;

fn main() {
    // Ohjelman käynnistys

    let mut world1 = World::create_world();
    let library = Room::new_room("library", "Theres some books in here");
    world1.add_room(library);
    let hallway = Room::new_room("hallway", "This leads some where");
    world1.add_room(hallway);

    match world1.get_room("library") {
        Some(room) => println!("Room {} was found", room.get_room_name()),
        None => println!("No room was found"),
    }

    match world1.get_room_mut("library") {
        Some(room) => {
            room.add_item("old book");
            room.add_item("magic scroll");
        }
        None => println!("No room was found"),
    }
    println!("Room Library Contains:");
    match world1.get_room("Library") {
        Some(room) => {
            for i in room.get_items() {
                println!("- {i}");
            }
        }
        None => println!("No room was found"),
    }
    world1.connect_rooms("hallway", "library");

    match world1.get_room("library") {
        Some(room) => println!("{:?}", room.get_exits()),
        None => println!("No room was found"),
    }

    match world1.get_room("hallway") {
        Some(room) => println!("{:?}", room.get_exits()),
        None => println!("No room was found"),
    }

    let mut player1 = Player::new_player("player");

    println!("current room: {}", player1.get_current_room());

    player1.move_to_room("library");

    println!("current room: {}", player1.get_current_room());

    println!("Player health: {}", player1.player_health());

    println!("inventory: {:?}", player1.get_inventory());
    for item in player1.get_inventory() {
        println!("- {item}");
    }

    println!("{}", player1.player_is_alive());

    player1.player_takes_damage(100);

    println!("{}", player1.player_is_alive());

    player1.player_heals(95);

    println!("{}", player1.player_is_alive());

    println!("Player health: {}", player1.player_health());

    let lobby = Room::new_room("lobby", "This is the start");
    world1.add_room(lobby);
    world1.connect_rooms("lobby", "library");

    let mut game1 = Game::new_game(player1, world1);

    game1.print_game_status();

    println!("Can move to room: {}", game1.can_move_to("dungeon"));

    game1.move_player("hallway");
    game1.move_player("lobby");
    game1.move_player("library");
    game1.move_player("lobby");

    game1.run();
}
