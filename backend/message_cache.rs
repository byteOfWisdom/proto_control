use std::collections::{HashMap, VecDeque};
use message::{Message, Mtype};
use message_filter::{MessageFilter, match_filter};

const BUFFSIZE : usize  = 2048;

pub struct MessageCache {
    // stores messages in a hash map using the "from" field as the key
    // inside that list, all devices sending sending with that sender are mashed together
    // further more, any string matching will only be done as a last step, when all other params match
    // (i.e. the minimum message id)
    buffer: HashMap<Mtype, HashMap<String, VecDeque<Message>>>,
    current_id: u64,
}


impl MessageCache {
    pub fn new() -> Self {
        let mut mh = HashMap::new();
        mh.insert(Mtype::Data, HashMap::new());
        // mh.insert(Mtype::Query, HashMap::new());
        mh.insert(Mtype::Command, HashMap::new());
        mh.insert(Mtype::Misc, HashMap::new());
        mh.insert(Mtype::Invalid, HashMap::new());
        Self {
            buffer: mh,
            current_id: 0,
        }
    }

    pub fn log(&mut self, mut msg: Message) {
        self.current_id += 1;
        msg.id = self.current_id;
        let type_buffer = self.buffer.get_mut(&msg.mtype).unwrap();
        if let Some(v_ref) = type_buffer.get_mut(&msg.from) {
            v_ref.push_back(msg);
            if v_ref.len() > BUFFSIZE {
                let _ = v_ref.pop_front();
            }
        } else {
            type_buffer.insert(msg.from.clone(), VecDeque::from([msg]));
        }
    }

    pub fn get_match(&mut self, filter: MessageFilter) -> Option<Message> {
        // step one: find matching froms, to know which messages to query
        let type_buffer = self.buffer.get(&filter.mtype_cond[0]).unwrap();
        let mut best_match = &Message::new_empty();
        for matching_from in type_buffer.keys().filter(|&x| match_filter(&filter.sender_cond, x)) {
            let from_buffer = type_buffer.get(matching_from).unwrap();
            if filter.min_id == 0 {
                match from_buffer.back() {
                    Some(msg) => {if msg.id >= best_match.id {best_match = msg;}}
                    _ => {}
                }
            } else {
                let front_id = match from_buffer.front() {
                    Some(msg) => Some(msg.id),
                    None => None,
                };

                let back_id = match from_buffer.back() {
                    Some(msg) => Some(msg.id),
                    None => None,
                };

                if front_id <= Some(filter.min_id) && back_id > Some(filter.min_id) {
                    // partitioned vecdeque
                    let next_id = from_buffer.partition_point(|x| x.id < filter.min_id);
                    if let Some(msg) = from_buffer.get(next_id + 1) {
                        if msg.id < best_match.id || best_match.mtype == Mtype::Invalid {
                            best_match = msg;
                        }
                    }
                } else if front_id > Some(filter.min_id) {
                    // vector is not partitioned because all values are abouve min id -> return first
                    if let Some(msg) = from_buffer.front() {
                        if msg.id < best_match.id || best_match.mtype == Mtype::Invalid {
                            best_match = msg;
                        }
                    }
                } else {
                    // all values are too big. don't do anything
                }
            }
        }
        return match best_match.mtype {
            Mtype::Invalid => None,
            _ => Some(best_match.clone()),
        };
    }
}

