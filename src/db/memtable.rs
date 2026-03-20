use crossbeam_skiplist::SkipMap;
use uuid::Uuid;
use bytes::Bytes;

pub struct MemTable {
    skip_list: SkipMap<Uuid, Bytes>
}

impl MemTable {
   pub fn new() -> MemTable {
       MemTable { skip_list: SkipMap::new() }
   }
   pub fn get(&self, key: &Uuid) -> Option<String> {
        self.skip_list.get(key)
            .map(|entry| {
                let b = entry.value().clone().to_vec();
                String::from_utf8(b)
                    .expect("Invalid UTF-8 Sequence")
            })
    }
    pub fn put(&self, s : String) -> Uuid {
        *self.skip_list
            .insert(Uuid::new_v4(), Bytes::from(s))
            .key()
    }
}

