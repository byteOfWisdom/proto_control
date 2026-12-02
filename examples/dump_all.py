import proto_control
from sys import argv

if __name__ == "__main__":
    ip = argv[1] if len(argv) > 1 else "localhost"
    uplink = proto_control.uplink("localhost", 8080, "test_recv")
    while(True):
        msg = uplink.request(mtype="data")
        print(msg) if msg else None
