mod message;
mod message_filter;
mod message_cache;

use std::io::{BufRead, BufReader, BufWriter, Write};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::net::{TcpListener, TcpStream};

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
    msg_dump: Sender<(Message, u64)>,
    response: Receiver<Option<Message>>,
    sock_reader: BufReader<TcpStream>,
    sock_writer: BufWriter<TcpStream>,
}


impl NetIF {
    fn new(sock: TcpStream, inc_dump: Sender<(Message, u64)>, response: Receiver<Option<Message>>) -> Self {
        let sock_reader = BufReader::new(sock.try_clone().unwrap());
        let sock_writer = BufWriter::new(sock.try_clone().unwrap());
        Self {
            // sock: sock,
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
        self.msg_dump.send((msg, 0)).unwrap();
    }

    fn query(&mut self, query: Message) -> Message {
        self.msg_dump.send((query, 0)).unwrap();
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
    from_conn: Receiver<(Message, u64)>,
    to_conn: Sender<Option<Message>>,
}

impl ConnInterface {
    pub fn get_msg(&mut self) -> Option<(Message, u64)> {
        return rto!(self.from_conn.try_recv());
    }

    pub fn reply(&mut self, msg: Option<Message>) {
        _ = self.to_conn.send(msg);
    }

}


fn management_thread(new_conns: Receiver<ConnInterface>) {
    let mut conns : Vec<ConnInterface> = vec![];
    let mut cache = MessageCache::new();
    loop {
        // TODO: implement culling of inactive connections for better processing times and avoiding mem leaks (over very long times)
        match new_conns.try_recv() {
            Ok(new_conn) => conns.push(new_conn),
            Err(_) => {},
        }

        for conn in conns.iter_mut() {
            if let Some((msg, _)) = conn.get_msg() {
                // TODO: don't log requests, instead fullfill them
                if msg.mtype == Mtype::Query {
                    // dbg!("got a query!");
                    let filter = MessageFilter::from_message(msg).unwrap_or(MessageFilter::empty());
                    // dbg!(filter.clone());
                    let resp = cache.get_match(filter);
                    conn.reply(resp);
                }
                else {
                    cache.log(msg);
                }
                // println!("got message");
            }
        }
    }
}


fn make_interface_pair(stream: TcpStream) -> (ConnInterface, NetIF) {
    let (inc_sender, inc_receiver) = channel::<(Message, u64)>();
    let (resp_sender, resp_receiver) = channel::<Option<Message>>();
    let conn_if = ConnInterface{
        from_conn: inc_receiver,
        to_conn: resp_sender
    };
    let net_if = NetIF::new(stream, inc_sender, resp_receiver);
    return (conn_if, net_if);
}


fn main() {
    // TODO: implement config via commandline args
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    let (manage_send, manage_recv) = channel::<ConnInterface>();

    thread::spawn(move || {management_thread(manage_recv);});

    for maybe_stream in listener.incoming() {
        let stream = unwrap_or_continue!(maybe_stream);
        let (conn_if, net_if) = make_interface_pair(stream);
        manage_send.send(conn_if).unwrap();
        thread::spawn(move || {handle_tcp_conn(net_if);});
    }
}
