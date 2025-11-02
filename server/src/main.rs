use ipc_channel::ipc::{IpcOneShotServer, IpcReceiver, IpcSender};

fn main() {
    let (server, name) =
        IpcOneShotServer::<(IpcSender<Vec<u8>>, IpcReceiver<Vec<u8>>)>::new().unwrap();
    println!("server name:{}", name);

    // Wait for a client to connect and send its channel endpoints.
    println!("Waiting for client to connect...");

    // These two variables, tx_to_client and rx_from_client,
    //  are the channel endpoints that the client created and sent to the server.
    let (_, (tx_to_client, rx_from_client)) = server.accept().unwrap();
    println!("Client connected!");

    // 1. Receive a message from the client.
    let received_msg = rx_from_client.recv().unwrap();
    let received_str = String::from_utf8(received_msg).unwrap();
    println!("Server received: '{}'", received_str);

    // 2. Send a reply back to the client.
    let reply = "Hello from server!".as_bytes().to_vec();
    println!("Server sending reply...");
    tx_to_client.send(reply).unwrap();

    println!("Server finished.");
}
