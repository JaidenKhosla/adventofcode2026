use std::{fs::File, io::Read, collections::{HashMap, HashSet}, sync::{Arc, Mutex}};

pub fn day_7()
{
    let mut text = String::new();
    let _ = File::open("./inputs/day_6.txt").unwrap().read_to_string(&mut text);

    let mut eqs: Arc<Mutex<HashMap<String, (Box<dyn Fn() -> (i32, i32)>, Vec<String>)>>> = Arc::new(Mutex::new(HashMap::new()));

    for line in text.split("\n")
    {
        let split = line.split(" ").map(|a| String::from(a)).collect::<Vec<String>>();

        if line.contains("is at")
        {
            let coords = get_coords(&split[3]);
            let title = split[0].clone();


            let handler: Box<dyn Fn() -> (i32, i32)> = Box::new(move || {coords});
            eqs.lock().unwrap().insert(title, (handler, vec![]));
        
        } else if line.contains("from") {
            let coords = get_coords(&split[2]);

            let title = split[0].clone();
            let destination = split[4].clone();

            let destination_clone = destination.clone();

            let cloned_map = Arc::clone(&eqs);

            let value: (Box<dyn Fn() -> (i32, i32)>, Vec<String>) = (Box::new(move || -> (i32, i32) {
                let pos = cloned_map.lock().unwrap().get(&destination).unwrap().0();

                return (pos.0 + coords.0, pos.1 + coords.1);
            }), vec![destination_clone]);

            eqs.lock().unwrap().insert(title, value);
        } else if line.contains("is between")
        {
            let title = split[0].clone();
            
            let a = split[3].clone();
            let b = split[4].clone();

            let a_clone = a.clone();
            let b_clone = b.clone();

            let cloned_map = Arc::clone(&eqs);

            let value: (Box<dyn Fn() -> (i32, i32)>, Vec<String>) = (Box::new(move || -> (i32, i32) {
                // let pos = cloned_map.lock().unwrap().get(&destination).unwrap().0();
                let a_pos = cloned_map.lock().unwrap().get(&a).unwrap().0();
                let b_pos = cloned_map.lock().unwrap().get(&b).unwrap().0();

                return ((a_pos.0 + b_pos.0)/2, (a_pos.1 + b_pos.1)/2);
            }), vec![a_clone, b_clone]);

            eqs.lock().unwrap().insert(title, value);
        }

    }

    // eqs.sort_by_key(|a| a.1.)
    let mut resolved: HashSet<String> = HashSet::new();

    let mut queue = LinkedList::new();
}

fn get_coords(unparsed_coords: &str) -> (i32, i32)
{
    let split = unparsed_coords.split(",").map(|a| String::from(a)).collect::<Vec<String>>();

    ( split[0].parse().unwrap(), split[1].parse().unwrap())
}  