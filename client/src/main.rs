use ipc_channel::ipc::{self, IpcReceiver, IpcSender};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: client <server_name>");
        return;
    }
    let server_name = &args[1];
    println!("Client connecting to server: {}", server_name);

    // Channel 1: For the client to send messages TO the server.
    // The client keeps the sender (`tx_to_server`).
    // The server will get the receiver (`rx_from_client_pov`).
    let (tx_to_server, rx_from_client_pov): (IpcSender<Vec<u8>>, IpcReceiver<Vec<u8>>) =
        ipc::channel().unwrap();

    // Channel 2: For the server to send messages back TO the client.
    // The server will get the sender (`tx_to_client_pov`).
    // The client keeps the receiver (`rx_from_server`).
    let (tx_to_client_pov, rx_from_server): (IpcSender<Vec<u8>>, IpcReceiver<Vec<u8>>) =
        ipc::channel().unwrap();

    // Connect to the server's one-shot bootstrap channel.
    let server_bootstrap: IpcSender<(IpcSender<Vec<u8>>, IpcReceiver<Vec<u8>>)> =
        IpcSender::connect(server_name.to_string()).unwrap();

    // Send the server the two endpoints it needs to communicate with us.
    println!("Client sending channel endpoints...");
    server_bootstrap
        .send((tx_to_client_pov, rx_from_client_pov))
        .unwrap();

    // 1. Send a message to the server using our sender.
    let msg = "Hello from client!".as_bytes().to_vec();
    println!("Client sending message...");
    tx_to_server.send(msg).unwrap();

    // 2. Wait for a reply from the server on our receiver.
    println!("Client waiting for reply...");
    let reply_msg = rx_from_server.recv().unwrap();
    let reply_str = String::from_utf8(reply_msg).unwrap();
    println!("Client received: '{}'", reply_str);
}
