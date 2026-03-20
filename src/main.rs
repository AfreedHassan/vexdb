mod db;
use db::collection::Collection;
use db::vec2::Vec2;
use db::memtable::MemTable;

fn main() {
    let collection = Collection::new(5, 10.0);
    print!("{}", collection);
    match collection.query(Vec2::new(0.0, 0.0)) {
        Some(v) => println!("Closest is: {v:?}"),
        None => println!("empty collection/index")
    }
    let mem_table = MemTable::new();
    let id = mem_table.put(String::from("This is VexDB"));
    match mem_table.get(&id) {
        Some(s) => println!("{s:?}"),
        None => println!("not found")
    }
}
