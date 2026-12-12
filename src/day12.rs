use std::collections::HashMap;

pub fn solve(input: String) {
    let rooms = parse_rooms(input);

    let expanded = expand_recursively_n_times(&rooms, rooms.get(&'T').unwrap().clone().0, 8);
}

fn expand_recursively_n_times(
    rooms: &HashMap<char, (Room, Room)>,
    room: Room,
    times: usize,
) -> Room {
    if times == 0 {
        return room;
    }

    let expanded_room = expand(rooms, &room);
    expand_recursively_n_times(rooms, expanded_room, times - 1)
}

fn expand(rooms: &HashMap<char, (Room, Room)>, room: &Room) -> Room {
    let mut expanded_room = Vec::new();

    for row in room {
        let sub_rooms: Vec<&Room> = row
            .iter()
            .map(|c| {
                &rooms
                    .get(c)
                    .unwrap_or_else(|| panic!("unknown room {c:?}"))
                    .0
            })
            .collect();

        let sub_height = sub_rooms.first().map_or(0, |r| r.len());
        for sub_row in 0..sub_height {
            expanded_room.push(
                sub_rooms
                    .iter()
                    .flat_map(|r| r[sub_row].iter().copied())
                    .collect(),
            );
        }
    }

    expanded_room
}

type Room = Vec<Vec<char>>;

fn parse_rooms(input: String) -> HashMap<char, (Room, Room)> {
    let mut rooms = HashMap::new();

    for block in input.split("Room \"").filter(|b| !b.trim().is_empty()) {
        let (name, body) = block.split_once("\":").expect("malformed room header");
        let name = name.chars().next().expect("empty room name");

        let mut grids = body
            .split("\n\n")
            .map(|grid| {
                grid.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(|l| l.chars().collect::<Vec<char>>())
                    .collect::<Room>()
            })
            .filter(|grid| !grid.is_empty());

        let first = grids.next().expect("room is missing its first grid");
        let second = grids.next().expect("room is missing its second grid");
        rooms.insert(name, (first, second));
    }

    rooms
}
