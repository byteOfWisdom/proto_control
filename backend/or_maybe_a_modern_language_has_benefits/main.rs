mod message;
mod message_filter;
mod message_cache;

use std::io::{BufRead, BufReader, BufWriter, Write};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::net::{TcpListener, TcpStream};
// use std::collections::{HashMap};

use message::{Message, Mtype, valid_response_mtype, parse_message};
use message_cache::{MessageCache};
use message_filter::{MessageFilter};


macro_rules! rto {
    ($x:expr) => {
        match $x {
            Ok(y) => Some(y),
            Err(_) => None,
        }
    }
}


macro_rules! unwrap_or_continue {
    ($x:expr) => {
        match $x {
            Ok(y) => y,
            Err(_) => {continue;},
        }
    }
}


struct NetIF {
    // sock: TcpStream,
    id: usize,
    msg_dump: Sender<(Message, usize)>,
    response: Receiver<Option<Message>>,
    sock_reader: BufReader<TcpStream>,
    sock_writer: BufWriter<TcpStream>,
}


impl NetIF {
    fn new(sock: TcpStream, inc_dump: Sender<(Message, usize)>, response: Receiver<Option<Message>>, id: usize) -> Self {
        let sock_reader = BufReader::new(sock.try_clone().unwrap());
        let sock_writer = BufWriter::new(sock.try_clone().unwrap());
        Self {
            id: id,
            msg_dump: inc_dump,
            response: response,
            sock_reader: sock_reader,
            sock_writer: sock_writer
        }
    }


    fn get_msg(&mut self) -> Message {
        let mut buffer: Vec<u8> = vec![];
        let n_chars = self.sock_reader.read_until(b'\0', &mut buffer);
        return match n_chars {
            Ok(0) => Message::new_empty(),
            Err(_) => Message::new_empty(),
            Ok(_) => {
                let msg_string = String::from_utf8(buffer).unwrap();
                let msg = parse_message(msg_string).unwrap_or(Message::new_empty());
                return msg;
            }
        }
    }

    fn send_msg(&mut self, msg: Message) { // TODO: propagate errors cleanly instead of unwrap
        self.sock_writer.write_all(msg.as_string().as_bytes()).unwrap();
        self.sock_writer.flush().unwrap();
    }

    fn cache(&mut self, msg: Message) {
        self.msg_dump.send((msg, self.id)).unwrap();
    }

    fn query(&mut self, query: Message) -> Message {
        self.msg_dump.send((query, self.id)).unwrap();
        let resp = self.response.recv().unwrap().unwrap_or(Message::new_empty());
        return resp;
    }
}


fn handle_tcp_conn(mut net_if: NetIF) {
    loop {
        let msg = net_if.get_msg();
        match msg.mtype {
            Mtype::Invalid => {},
            Mtype::Query => {
                let res = net_if.query(msg);
                if valid_response_mtype(res.mtype) {
                    net_if.send_msg(res);
                }
            },
            _ => {
                net_if.cache(msg);
            }, 
        };
    }
}


struct ConnInterface {
    to_conn: Sender<Option<Message>>,
    id: usize
}

impl ConnInterface {
    // pub fn get_msg(&mut self) -> Option<(Message, usize)> {
    //     return rto!(self.from_conn.try_recv());
    // }

    pub fn reply(&mut self, msg: Option<Message>) {
        _ = self.to_conn.send(msg);
    }

}

struct ManagementInterface {
    inc_recv: Receiver<(Message, usize)>,
    // conns: HashMap<usize, ConnInterface>,
    conns: Vec<ConnInterface>,
    new_conns: Receiver<ConnInterface>,
    reply_id: usize
}


impl ManagementInterface {
    pub fn new(new_conns: Receiver<ConnInterface>, inc_recv: Receiver<(Message, usize)>) -> Self {
        Self {
            inc_recv: inc_recv,
            // conns: HashMap::new(),
            conns: Vec::new(),
            new_conns: new_conns,
            reply_id: 0
        }
    }

    pub fn check_new(&mut self) {
        match self.new_conns.try_recv() {
            Ok(new_conn) => {
                let id = new_conn.id;
                self.conns.insert(id, new_conn);
            },
            Err(_) => {},
        }
    }

    pub fn get_msg(&mut self) -> Option<Message> {
        if let Some((msg, id)) = rto!(self.inc_recv.try_recv()) {
            self.reply_id = id;
            return Some(msg);
        }
        return None;
    }

    pub fn reply(&mut self, msg: Option<Message>) {
        // self.conns.get_mut(&self.reply_id).unwrap().reply(msg);
        self.conns[self.reply_id].reply(msg);
    }
}

fn management_thread(new_conns: Receiver<ConnInterface>, inc_receiver: Receiver<(Message, usize)>) {
    let mut cache = MessageCache::new();
    let mut manage_if = ManagementInterface::new(new_conns, inc_receiver);
    let mut check_timer = 0;
    loop {
        if check_timer > 100 {
            manage_if.check_new();
            check_timer = 0;
        } else {
            check_timer += 1;
        }
        if let Some(msg) = manage_if.get_msg() {
            // TODO: don't log requests, instead fullfill them
            if msg.mtype == Mtype::Query {
                // dbg!("got a query!");
                let filter = MessageFilter::from_message(msg).unwrap_or(MessageFilter::empty());
                // dbg!(filter.clone());
                let resp = cache.get_match(filter);
                manage_if.reply(resp);
            }
            else {
                cache.log(msg);
            }
            // println!("got message");
        }
    }
}


fn make_interface_pair(stream: TcpStream, id: usize, inc_sender: Sender<(Message, usize)>) -> (ConnInterface, NetIF) {
    let (resp_sender, resp_receiver) = channel::<Option<Message>>();
    let conn_if = ConnInterface{
        to_conn: resp_sender,
        id: id
    };
    let net_if = NetIF::new(stream, inc_sender, resp_receiver, id);
    return (conn_if, net_if);
}


fn main() {
    // TODO: implement config via commandline args
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    let (manage_send, manage_recv) = channel::<ConnInterface>();
    let (base_sender, base_receiver) = channel::<(Message, usize)>();

    thread::spawn(move || {management_thread(manage_recv, base_receiver);});

    let mut current_id = 0;
    for maybe_stream in listener.incoming() {
        let stream = unwrap_or_continue!(maybe_stream);
        let (conn_if, net_if) = make_interface_pair(stream, current_id, base_sender.clone());
        manage_send.send(conn_if).unwrap();
        thread::spawn(move || {handle_tcp_conn(net_if);});
        current_id += 1;
    }
}
