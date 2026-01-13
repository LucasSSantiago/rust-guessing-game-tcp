# Rust TCP Guessing Game (Multithreaded)

Um servidor de jogo de adivinhação desenvolvido em **Rust** utilizando comunicação via **TCP Sockets**. Este projeto demonstra a implementação de um serviço de rede capaz de lidar com múltiplos clientes simultâneos.

##  Funcionalidades
- **Comunicação Bidirecional:** Utiliza a biblioteca padrão `std::net` para gerenciar streams TCP.
- **Multithreading:** Suporte a múltiplos clientes simultâneos através de `std::thread`.
- **Segurança de Memória:** Implementação utilizando os conceitos de *Ownership* e *Borrowing* do Rust, prevenindo vulnerabilidades comuns em linguagens como C.

##  Tecnologias Utilizadas
- **Linguagem:** Rust
- **Crates:** `rand` (para geração do número secreto)
- **Ferramentas de Teste:** `netcat` (nc)

##  Como Rodar
1. Certifique-se de ter o Rust instalado.
2. Clone o repositório e compile o servidor:
   ```bash
   cargo run