use crate::combat::Enemy;
use std::{collections::HashMap, vec};

pub struct Room {
    name: String,
    description: String,
    exits: Vec<String>,
    items: Vec<String>,
    enemy: Option<Enemy>,
}

pub struct World {
    rooms: HashMap<String, Room>,
}

impl Room {
    pub fn new_room(name: &str, description: &str, enemy: Option<Enemy>) -> Self {
        Self {
            name: String::from(name),
            description: String::from(description),
            exits: Vec::new(),
            items: Vec::new(),
            enemy,
        }
    }

    pub fn add_item(&mut self, item: &str) {
        self.items.push(String::from(item));
    }

    pub fn get_room_name(&self) -> &str {
        &self.name
    }

    pub fn get_items(&self) -> &[String] {
        &self.items
    }

    pub fn add_exits(&mut self, room_name: &str) {
        self.exits.push(String::from(room_name));
    }

    pub fn get_exits(&self) -> &[String] {
        &self.exits
    }

    pub fn get_room_description(&self) -> &str {
        &self.description
    }

    pub fn remove_item(&mut self, item: &str) -> bool {
        if let Some(index) = self.items.iter().position(|r| r == item) {
            self.items.remove(index);
            true
        } else {
            false
        }
    }
    pub fn get_enemy_mut(&mut self) -> Option<&mut Enemy> {
        self.enemy.as_mut()
    }
    pub fn get_enemy(&self) -> Option<&Enemy> {
        self.enemy.as_ref()
    }
}
impl World {
    pub fn create_world() -> Self {
        Self {
            rooms: HashMap::new(),
        }
    }

    pub fn add_room(&mut self, room: Room) {
        self.rooms.insert(String::from(room.get_room_name()), room);
    }

    pub fn get_room(&self, name: &str) -> Option<&Room> {
        self.rooms.get(name)
    }

    pub fn get_room_mut(&mut self, name: &str) -> Option<&mut Room> {
        self.rooms.get_mut(name)
    }

    pub fn connect_rooms(&mut self, room1: &str, room2: &str) {
        let exits = vec![room1, room2];
        for (i, room) in exits.iter().enumerate() {
            let connect_room;
            if i == 0 {
                connect_room = room2;
            } else {
                connect_room = room1;
            }
            match self.get_room_mut(room) {
                Some(found_room) => found_room.add_exits(connect_room),
                None => println!("No room was found"),
            }
        }
    }
}
