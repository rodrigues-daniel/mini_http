# Mini Servidor HTTP em Rust

Este é um projeto **pessoal** criado para estudar e compreender os fundamentos de redes, sockets TCP e o funcionamento interno do protocolo HTTP utilizando a linguagem **Rust**. A ideia é construir um servidor HTTP minimalista **do zero**, sem depender de frameworks, explorando cada estágio do processo.

---

## 🎯 Objetivo do Projeto

O objetivo principal é aprender na prática:

* Como funciona um servidor HTTP em baixo nível
* Como manipular conexões via `TcpListener` e `TcpStream`
* Estrutura básica de um request e response HTTP
* Como interpretar métodos HTTP (GET, POST etc.)
* Como enviar respostas válidas seguindo o protocolo
* Como construir um roteador simples
* Como evoluir para um servidor multithread
* Como evoluir futuramente para um servidor assíncrono (Tokio)

Este projeto serve como base para aplicações mais complexas com Rust, incluindo servidores web, frameworks próprios ou aprendizado para desenvolvimento blockchain onde redes P2P e baixo nível são essenciais.

---

## 📦 Funcionalidades Implementadas (até agora)

* Servidor TCP escutando na porta 7878
* Recebimento e leitura de requisições HTTP brutas
* Respostas HTTP básicas (status, headers e body)
* Roteamento simples baseado na primeira linha do request
* Páginas de exemplo (`/` e `/hello`)
* Página 404 customizada

---

## 🚀 Futuras Implementações

Este projeto será expandido com as seguintes funcionalidades:

### 🔧 Nível Intermediário

* Suporte a múltiplas threads (Thread Pool)
* Estrutura mais robusta de parsing HTTP
* Suporte ao método POST
* Servir arquivos estáticos (HTML, CSS, JS)
* Logging mais detalhado

### ⚡ Nível Avançado

* Implementar um servidor completamente assíncrono usando Tokio
* Suporte a WebSocket
* Criar um pequeno "framework" inspirado em Axum/Express
* Middleware simples (ex: logs, autenticação fake, métricas)
* Benchmarks com `wrk` e otimizações

---

## 🛠️ Tecnologias Utilizadas

* Rust (stable)
* Biblioteca padrão (`std::net`)
* Cargo como gerenciador e build system

---

## ▶️ Como Rodar

1. Instale Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. Clone o repositório:

```bash
git clone https://github.com/SEU_USUARIO/mini-http-rust.git
cd mini-http-rust
```

3. Execute o servidor:

```bash
cargo run
```

4. Acesse no navegador:

```
http://127.0.0.1:7878
```

---

## 🧩 Motivação

Este projeto é parte da minha jornada para me tornar um desenvolvedor mais sólido em Rust, entendendo o ecossistema e aprendendo como servidores realmente funcionam internamente.

Também faz parte do meu aprendizado contínuo em arquitetura backend, sistemas distribuídos e tecnologias relacionadas a blockchain.

---

## 📄 Licença

Projeto pessoal, livre para estudos e melhorias.
