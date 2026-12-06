import proto_control
from sys import argv


ip = argv[1] if len(argv) > 1 else "localhost"
uplink = proto_control.uplink(ip, 8080, "test_prog")
uplink_b = proto_control.uplink(ip, 8080, "test_prog_b")


if __name__ == "__main__":
    # check if sequential sends can get requested correctly
    for i in range(int(1e6)):
        uplink.send_message(str(i), "data")
        msg = uplink.request("test_prog", "data")
        while not msg:
            msg = uplink.request("test_prog", "data")
        # assert int(msg["content"]) == i - 1
        print(f"{msg["content"]}, {i}")
