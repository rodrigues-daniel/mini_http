use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Erro ao iniciar servidor");

    println!("Servidor rodando em http://127.0.0.1:7878");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buffer = [0; 1024];

                // Lê o request
                stream.read(&mut buffer).unwrap();
                let request = String::from_utf8_lossy(&buffer[..]);

                // Log básico
                println!("Recebido:\n{}", request);

                // Monta uma resposta HTTP simples
                let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n
                    <html>
                        <body>
                            <h1>Olá do Mini Servidor Rust!</h1>
                        </body>
                    </html>";

                // Envia resposta
                stream.write_all(response.as_bytes()).unwrap();
            }
            Err(e) => {
                println!("Erro na conexão: {}", e);
            }
        }
    }
}
