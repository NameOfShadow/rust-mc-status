<div align="center">
  <img src="assets/logo.svg" alt="rust-mc-status logo" width="160" height="160">
  <h1>rust-mc-status</h1>
  <p><strong>Асинхронная Rust-библиотека для получения статуса серверов Minecraft Java и Bedrock.</strong></p>
  <p>
    <a href="https://crates.io/crates/rust-mc-status"><img alt="crates.io" src="https://img.shields.io/crates/v/rust-mc-status"></a>
    <a href="https://docs.rs/rust-mc-status/3.0.0/rust_mc_status/"><img alt="docs.rs 3.0.0" src="https://docs.rs/rust-mc-status/badge.svg?version=3.0.0"></a>
    <a href="https://github.com/NameOfShadow/rust-mc-status/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/NameOfShadow/rust-mc-status/actions/workflows/ci.yml/badge.svg"></a>
    <a href="Cargo.toml"><img alt="Rust 1.88+" src="https://img.shields.io/badge/rustc-1.88+-ab6000.svg"></a>
    <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
    <a href="https://crates.io/crates/rust-mc-status"><img alt="Downloads" src="https://img.shields.io/crates/d/rust-mc-status.svg"></a>
  </p>
  <p><a href="README.md">English</a></p>
</div>

<p align="center">
  <a href="examples/status.rs"><img src="assets/status.gif" width="592" alt="Запрос к Hypixel с числом игроков, версией и задержкой"></a>
</p>

## Установка

Требуется Rust 1.88 или новее.

```sh
cargo add rust-mc-status
cargo add tokio --features macros,rt-multi-thread
```

## Быстрый старт

Чтобы получить статус Java-сервера, скопируйте код в `src/main.rs` и выполните `cargo run`.

```rust,no_run
use rust_mc_status::{StatusExt, ping_java};

#[tokio::main]
async fn main() -> Result<(), rust_mc_status::McError> {
    let status = ping_java("mc.hypixel.net").await?;
    println!("Players   {}", status.display_players());
    println!("Version   {}", status.version());
    println!("Latency   {:.1} ms", status.latency_ms());
    Ok(())
}
```

Замените `mc.hypixel.net` на имя своего сервера или адрес вида `хост:порт`. Для Java по умолчанию используется TCP-порт `25565`. В Unix и Windows укажите только домен, чтобы клиент нашёл сервер Minecraft через системный DNS (SRV). Явно указанный порт, включая `25565`, отключает поиск SRV.

### Bedrock Edition

Для сервера Bedrock используйте `ping_bedrock`. Клиент работает по протоколу RakNet через UDP, обычно на порту `19132`. Методы `game_mode()` и `motd2_clean()` возвращают режим игры и вторую строку приветствия. Hypixel работает только с Java Edition.

## Один клиент для нескольких серверов

Один `McClient` позволяет использовать общий кэш DNS и SRV. В этом примере запросы идут параллельно, на каждый отводится три секунды. Если один сервер не ответит, результат второго останется доступен.

```rust,no_run
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let client = McClient::builder().timeout(Duration::from_secs(3)).build();

    let java = async { client.java("127.0.0.1:25565").await };
    let bedrock = async { client.bedrock("127.0.0.1:19132").await };
    let (java, bedrock) = tokio::join!(java, bedrock);

    match java {
        Ok(s) => println!("Java     {} players | {}", s.display_players(), s.version()),
        Err(e) => eprintln!("Java     unknown ({e})"),
    }
    match bedrock {
        Ok(s) => println!(
            "Bedrock  {} players | {}",
            s.display_players(),
            s.game_mode()
        ),
        Err(e) => eprintln!("Bedrock  unknown ({e})"),
    }
}
```

## Проверка списка серверов

Если адреса приходят из конфигурации, используйте `ping_many` с ограничением числа одновременных запросов. Результаты идут в порядке завершения. У каждого ответа и каждой ошибки есть исходный адрес.

```rust,no_run
use rust_mc_status::{McClient, ServerEdition, ServerInfo};

#[tokio::main]
async fn main() {
    let client = McClient::builder().max_parallel(4).build();
    let servers = [
        ServerInfo { address: "127.0.0.1:25565".into(), edition: ServerEdition::Java },
        ServerInfo { address: "127.0.0.1:19132".into(), edition: ServerEdition::Bedrock },
    ];

    for (server, result) in client.ping_many(&servers).await {
        match result {
            Ok(status) => match status.players() {
                Some((n, max)) => println!("{}: {n}/{max}", server.address),
                None => println!("{}: no player count", server.address),
            },
            Err(e) => eprintln!("{}: {e}", server.address),
        }
    }
}
```

Для одного адреса с редакцией, выбранной во время выполнения, используйте `client.server(address, edition).await?`.

## Таймауты и кэш ответов

Если несколько запросов обращаются к одному серверу, включите кэш ответов у общего клиента. Здесь он хранит до 128 ответов по десять секунд каждый. Второй вызов может получить результат первого из кэша.

```rust,no_run
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), rust_mc_status::McError> {
    let client = McClient::builder()
        .timeout(Duration::from_secs(3))
        .response_cache(Duration::from_secs(10), 128)
        .build();

    for _ in 0..2 {
        let status = client.java("127.0.0.1:25565").await?;
        let players = status.display_players();
        if status.is_cached() {
            println!("{players} players (cached)");
        } else {
            println!("{players} players ({:.1} ms)", status.latency_ms());
        }
    }
    Ok(())
}
```

У ответа из кэша задержка равна нулю. Исключайте такие ответы из сетевых метрик. Чтобы ограничить один запрос секундой, вызовите `client.java(address).timeout(Duration::from_secs(1)).await?`. В эту секунду входят DNS, ожидание общего запроса и сетевой обмен. При таймауте состояние сервера остаётся неизвестным.

## Статус Java-сервера в JSON

Выполните `cargo add serde_json`, чтобы подготовить короткий ответ для API. Сервер может не прислать иконку. В JSON попадёт только признак её наличия.

```rust,no_run
use rust_mc_status::ping_java;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let status = ping_java("127.0.0.1:25565").await?;
    let summary = serde_json::json!({
        "motd": status.motd_clean(),
        "online": status.players_online(),
        "max": status.players_max(),
        "has_icon": status.favicon().is_some(),
    });
    println!("{summary}");
    Ok(())
}
```

Для [полной записи JSON](examples/status_json.rs) вызовите `serde_json::to_string(&status)?`. При сериализации пропускаются иконка и исходные данные Java. Метод `motd_clean()` убирает коды форматирования Minecraft. Перед выводом экранируйте текст для целевого формата.

## Дополнительные возможности

Функция `tower` добавляет поддержку промежуточных обработчиков, а `proxy` позволяет запрашивать Java-серверы через SOCKS5 или HTTP CONNECT. Для подключения обеих функций используйте `full`. Запросы Bedrock через прокси возвращают `UdpUnsupported`.

[Справочник API](https://docs.rs/rust-mc-status/) · [Расширенные настройки](ADVANCED.ru.md) · [Примеры](examples) · [Переход с 2.x](CHANGELOG.md#migration-guide-2x--300) · [MIT](LICENSE)
