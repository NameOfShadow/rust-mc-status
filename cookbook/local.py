"""Run a command with single-use loopback fixtures. Requires Python 3."""
import socket, subprocess, sys, threading

def varint(n):
    return bytes([n]) if n < 128 else bytes([128 | (n & 127)]) + varint(n >> 7)

def java(listener):
    conn, _ = listener.accept()
    listener.close()
    with conn:
        with conn.makefile('rb') as f:
            for _ in range(2):
                size = f.read(1)[0]
                assert size < 128 and len(f.read(size)) == size
        data = b'{"version":{"name":"demo","protocol":47},"players":{"online":3,"max":8},"description":{"text":"","extra":["Hello ","Rust"]}}'
        frame = b'\x00' + varint(len(data)) + data
        conn.sendall(varint(len(frame)) + frame)

def bedrock(sock):
    ping, peer = sock.recvfrom(1024)
    assert ping[0] == 1
    data = b'MCPE;Birch Camp;766;1.21.50;5;16;42;Local;Survival;1;19132;19133;'
    sock.sendto(b'\x1c' + ping[1:9] + (42).to_bytes(8, 'big') + ping[9:25] + len(data).to_bytes(2, 'big') + data, peer)

with socket.socket() as tcp, socket.socket(type=socket.SOCK_DGRAM) as udp:
    tcp.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    tcp.bind(('127.0.0.1',25565))
    tcp.listen(1)
    udp.bind(('127.0.0.1',19132))
    for fn, sock in [(java,tcp),(bedrock,udp)]:
        threading.Thread(target=fn,args=(sock,),daemon=True).start()
    sys.exit(subprocess.call(sys.argv[1:]))
