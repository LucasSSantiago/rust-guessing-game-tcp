use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use rand::Rng;
use std::thread;

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0u8; 512];
    let mut rng = rand::rng();
    let secret_number : u32 = rng.random_range(1..=100);
    
    stream.write_all(b"Jogo de adivinhacao, tente adivinhar o numero correto!!\n").unwrap();
    
    loop {
        match stream.read(&mut buffer) {
            Ok(size) => {
                if size == 0 { 
                    println!("cliente Desconectou.");
                    break;
                }

                let mensagem = String::from_utf8_lossy(&buffer[0..size]);

                match mensagem.trim().parse::<u32>() {
                    Ok (guess) => {
                        if guess == secret_number {
                            stream.write_all(b"voce acertou").unwrap();
                            break;
                        }
                        else if guess < secret_number {
                            stream.write_all(b"muito baixo\n").unwrap();
                        }
                        else if guess > secret_number {
                            stream.write_all(b"muito alto\n").unwrap();
                        }
                    },
                    Err(_) => {
                        stream.write_all(b"digite apenas numeros").unwrap();                   
                    }
                }
                // println!("recebidos {}", String::from_utf8_lossy(&buffer[0..size]));
                // if let Err(e) = stream.write_all(&buffer[0..size]) {
                //     eprintln!("Erro ao enviar dados: {}", e);
                //     break;
                // }
            }
            Err(e) => {
                eprintln!("Erro na leitura: {}", e);
                break;
            }
        }
    }
    
}

fn main() {
    let listener = TcpListener::bind("0.0.0.0:8080").expect("nao foi possivel bindar na porta");
    println!("Servidor Echo rodando em 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                println!("Novo cliente conectadao");
                thread::spawn( move || {
                    handle_client(s);
                });
            }

            Err(e) => {
                eprintln!("Erro ao aceitar a conexao {}", e);
            }
        }
    }
}
