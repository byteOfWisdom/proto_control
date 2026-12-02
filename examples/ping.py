import proto_control
from time import sleep
from sys import argv

if __name__ == "__main__":
    ip = argv[1] if len(argv) > 1 else "localhost"
    uplink = proto_control.uplink(ip, 8080, "test_ping")

    i = 0
    while (True):
        uplink.send_message(f"test {i}", "data")
        # sleep(0.001)
        i += 1
