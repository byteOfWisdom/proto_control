use std::ffi::{CStr, c_char};
use message::{Message, Mtype, str_to_mtype};

unsafe extern "C" {
    fn fnmatch(pattern: *const c_char, string: *const c_char, flags: i32) -> i32;
}


pub fn match_filter(filter: &str, test_string: &str) -> bool {
    let sanitized_test_string = String::from(test_string) + "\0";
    let cstr_filter: &CStr = CStr::from_bytes_until_nul(filter.as_bytes()).unwrap();
    let cstr_test: &CStr = CStr::from_bytes_until_nul(sanitized_test_string.as_bytes()).unwrap();
    unsafe {
        return fnmatch(cstr_filter.as_ptr(), cstr_test.as_ptr(), 0) == 0;
    }
}

#[derive(Debug, Clone)]
pub struct MessageFilter {
    pub min_id: u64,
    pub sender_cond: String, //TODO: this has to be vec<string>
    pub mtype_cond: Vec<Mtype>, //TODO: this actually doesn't have to be vec
    pub content_cond: String, // NOTE: currently not in use. maybe just remove
}

impl MessageFilter {
    pub fn empty() -> Self {
        Self {
            min_id: u64::MAX,
            sender_cond: String::new(),
            mtype_cond: vec![Mtype::Invalid],
            content_cond: String::new(),
        }
    }

    pub fn assign(&mut self, key: &str, value: &str) {
        // ENSURE THAT ALL FILTER STRING HAVE NULL TERMINATORS!!!!!!!!
        match key {
            "min_id" => {self.min_id = value.parse::<u64>().unwrap_or(0);},
            "sender_cond" => {self.sender_cond = String::from(value) + "\0";}
            // "sender_cond" => {self.sender_cond = String::from(value);}
            "content_cond" => {self.content_cond = String::from(value) + "\0";}
            "mtype_cond" => {self.mtype_cond = vec![str_to_mtype(value)];}
            _ => {},
        };
    }

    pub fn from_message(msg: Message) -> Option<Self> {
        // ENSURE THAT ALL FILTER STRING HAVE NULL TERMINATORS!!!!!!!!
        // dbg!(msg.clone());
        let content = msg.content;
        let mut res = Self::empty();
        for kv_pair in content.split(";") {
            let mut kv = kv_pair.split("=");
            let key = kv.next()?;
            let value = kv.next()?;
            // dbg!(key, value);
            res.assign(key, value);
            // dbg!(res.clone());
        }
        // dbg!(res.clone());
        return Some(res);
    }
}

