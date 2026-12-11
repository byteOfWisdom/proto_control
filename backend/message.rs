use std::cmp::Ordering;

pub fn parse_message(raw_message: String) -> Option<Message> {
    let mut chunks = raw_message.split("|");
    let sender_device = chunks.next()?;
    let sender = chunks.next()?;
    let mtype = str_to_mtype(chunks.next()?);
    let content = chunks.next()?;

    return Some(Message{
        id: 0,
        from_device: String::from(sender_device),
        from: String::from(sender),
        mtype: mtype,
        content: String::from(content).replace("\0", "")
    });
}


pub fn str_to_mtype(type_str: &str) -> Mtype {
    match type_str {
        "Q" => Mtype::Query,
        "D" => Mtype::Data,
        "C" => Mtype::Command,
        "M" => Mtype::Misc,
        _ => Mtype::Invalid,
    }
}

fn mtype_to_string(mtype: Mtype) -> String {
    match mtype {
        Mtype::Query => String::from("Q"),
        Mtype::Data => String::from("D"),
        Mtype::Command => String::from("C"),
        Mtype::Misc => String::from("M"),
        Mtype::Invalid => String::from("I")
    }
}

// TODO: add mtype QueryWait. set it to block until matching packet has been found
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum Mtype {
    Data,
    Query,
    Command,
    Misc,
    Invalid
}

pub fn valid_response_mtype(mt: Mtype) -> bool {
    match mt {
        Mtype::Data => true,
        Mtype::Command => true,
        Mtype::Misc => true,
        Mtype::Invalid => true,
        _ => false
    }
}

#[derive(Clone, Debug)]
pub struct Message {
    pub id: u64,
    pub from_device: String,
    pub from: String,
    pub mtype: Mtype,
    pub content: String
}

impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Message {}


impl Ord for Message {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl PartialOrd for Message {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}


impl Message {
    pub fn new_empty() -> Self {
        Self {
            id: 0,
            from_device: String::new(),
            from: String::new(),
            mtype: Mtype::Invalid,
            content: String::new()
        }
    }

    pub fn as_string(&self) -> String {
        return format!("{}|{}|{}|{}|{}\0", self.from_device, self.from, mtype_to_string(self.mtype), self.id, self.content);
    }
}
