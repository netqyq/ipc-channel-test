# Two channels(How it works?)

We need two channels, one for send and another for receive. On the client side, we create two channels. For the send channel, we send the receive endpoint(`rx_from_client`) to the server. For the receive channel, we send the send point(`tx_to_client`) to the server.

`(tx_to_client, rx_from_client)`, were these two sent from the client?

Yes, absolutely. Those two variables, `tx_to_client` and `rx_from_client`, are the channel endpoints that the client created and sent to the server.

Here's the step-by-step flow:

1. **Client Creates Channels:** The client creates two separate channels to enable two-way communication.
    * One for sending messages **to** the server.
    * One for receiving messages **from** the server.

2. **Client Sends Endpoints:** In the client code, this line bundles the two specific endpoints that the server will need into a tuple and sends them over the initial connection:

    ````rust
    // filepath: /home/quyq/Documents/code/ipc-channel-test/client/src/main.rs
    // ...existing code...
    server_bootstrap
        .send((tx_to_client_pov, rx_from_client_pov))
        .unwrap();
    // ...existing code...
    ````

    * `tx_to_client_pov`: This is the **sender** the server will use to send replies back to the client.
    * `rx_from_client_pov`: This is the **receiver** the server will use to get messages from the client.

3. **Server Receives Endpoints:** In the server code, `server.accept()` waits for that exact tuple. When it arrives, it unpacks it into the local variables `tx_to_client` and `rx_from_client`.

    ````rust
    // filepath: /home/quyq/Documents/code/ipc-channel-test/server/src/main.rs
    // ...existing code...
    let (_, (tx_to_client, rx_from_client)) = server.accept().unwrap();
    // ...existing code...
    ````

So, `tx_to_client` on the server is the other end of the channel where the client is listening with `rx_from_server`. And `rx_from_client` on the server is the other end of the channel where the client is sending with `tx_to_server`.
