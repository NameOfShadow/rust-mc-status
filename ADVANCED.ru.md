# Расширенные настройки

[Быстрый старт](README.ru.md) · [English](ADVANCED.md)

## Как читать ответы

Для Bedrock поддерживается RakNet через UDP. Серверы только с NetherNet не поддерживаются.

Сохраните клиент между проверками, чтобы использовать кэш DNS и SRV. Если редакция определяется при запуске, вызовите `client.server(addr, edition)`. Чтобы хранить ответы десять секунд, добавьте `.response_cache(Duration::from_secs(10), 8)` перед `.build()`.

У ответа из кэша `is_cached() == true` и нулевая задержка. Исключайте такие точки из графика задержки. Храните время последнего сетевого ответа в приложении. При таймауте текущее состояние неизвестно. Покажите последнее успешное наблюдение и его возраст. Для проверки готовности отключите кэш ответов и ограничьте общее время ожидания в приложении.

**Ответьте на команду бота.** Показывайте число игроков по счётчику сервера. Выборка в `status.raw().data` у Java бывает скрытой или неполной. По разнице выборок нельзя достоверно определить входы и выходы игроков. Проверяйте наличие `favicon()`. Даже после `motd_clean()` экранируйте текст для целевого формата.

**Передайте результат в другой процесс.** Для своего Java-сервера выполните в репозитории `cargo run --quiet --example status_json -- 127.0.0.1:25565`. При успехе в stdout появится один объект JSON. При ошибке процесс запишет сообщение в stderr и завершится с ненулевым кодом.

## Перенос бота с 2.x

| 2.x | 3.0.0 / 3.0.1 |
|---|---|
| `McClient::new().with_timeout(d)` | `McClient::builder().timeout(d).build()` |
| `client.ping(addr, edition).await?` | `client.server(addr, edition).await?` |
| `client.cache_stats()` | `client.cache_stats().await` |

Для выборки игроков сохраните разбор `ServerData::Java`. В [примере бота](cookbook/src/bin/bot.rs) счётчик остаётся доступным даже без списка имён. Обрабатывайте `McError::Network(NetworkError::Timeout)` отдельно. Вызов `.is_online().await` теряет причину ошибки. Очищайте DNS и SRV вместе через `clear_caches().await`, а ответы отдельно через `clear_response_cache().await`. См. [руководство по миграции](CHANGELOG.md#migration-guide-2x--300).

## Расширенная настройка

Дополнительные функции по умолчанию выключены. Для JSON добавьте `serde_json = "1"`. Для Tower укажите следующие зависимости вместе с Tokio.

```toml
rust-mc-status = { version = "3.0.1", features = ["tower"] }
tower = { version = "0.5", features = ["full"] }
```

В версии 3.0.1 `full` включает `proxy` и `tower`. В версии 3.0.0 с crates.io указывайте обе функции явно.

**Прокси для Bedrock.** В версии 3.0.0 при `socks5_with_udp` возможна отправка UDP напрямую. Избегайте этой конфигурации. В версии 3.0.1 при любом прокси запрос Bedrock возвращает `ProxyError::UdpUnsupported` до DNS-запроса и отправки UDP. Java поддерживает SOCKS5 и HTTP CONNECT.

Нулевую ёмкость кэша и нулевой параллелизм клиент заменяет единицей. Нулевой TTL отключает кэш ответов. Таймаут включает ожидание общего запроса, DNS и сетевой обмен.

### Клиент с настройками

```rust,no_run
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder()
        .timeout(Duration::from_secs(10))
        .max_parallel(20)
        .dns_cache_size(2048)
        .build();

    // Типизированный статус Java
    let java = client.java("127.0.0.1:25565").await?;
    println!("Версия   : {}", java.version());
    println!("Игроки   : {}", java.display_players());
    println!("Задержка : {:.0} мс", java.latency_ms());
    println!("MOTD     : {}", java.motd_clean());

    // Таймаут на уровне запроса — конфиг клиента не меняется
    let fast = client.java("127.0.0.1:25565")
        .timeout(Duration::from_secs(3))
        .await?;
    println!("Быстрая проверка: {} мс", fast.latency_ms() as u32);

    // Типизированный статус Bedrock
    let bedrock = client.bedrock("127.0.0.1:19132").await?;
    println!("Редакция : {}", bedrock.edition());
    println!("Игроки   : {}", bedrock.display_players());

    Ok(())
}
```

### Массовые запросы

```rust,no_run
use rust_mc_status::{McClient, ServerEdition, ServerInfo};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    let servers = vec![
        ServerInfo { address: "127.0.0.1:25565".into(), edition: ServerEdition::Java },
        ServerInfo { address: "127.0.0.1:19132".into(), edition: ServerEdition::Bedrock },
    ];

    for (server, result) in client.ping_many(&servers).await {
        match result {
            Ok(s) => println!("{}: онлайн ({:.0} мс)", server.address, s.latency),
            Err(e) => println!("{}: {}", server.address, e),
        }
    }
    Ok(())
}
```

### JSON-сериализация

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    let status = client.java("127.0.0.1:25565").await?;
    let compact = serde_json::to_string(&status)?;         // компактный
    let json = serde_json::to_string_pretty(&status)?;  // форматированный
    println!("{compact}\n{json}"); // favicon и raw_data исключены автоматически
    Ok(())
}
```

### Выбор редакции в рантайме

```rust,no_run
use rust_mc_status::McClient;
use rust_mc_status::ServerEdition;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    let edition: ServerEdition = "java".parse()?;

    // Полный статус
    let status = client.server("127.0.0.1:25565", edition).await?;

    // Преобразование результата пинга в булево значение
    let online = client.server("127.0.0.1:25565", edition)
        .timeout(Duration::from_secs(3))
        .is_online()
        .await;
    Ok(())
}
```

### Кастомные типы адресов

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    struct ServerId(String);
    impl From<ServerId> for String { fn from(s: ServerId) -> Self { s.0 } }

    let status = client.java(ServerId("127.0.0.1:25565".into())).await?;
    Ok(())
}
```

## Tower

Включите `features = ["tower"]`, чтобы использовать `McClient` как `tower::Service<PingRequestTower>`. Tower поддерживает ограничение частоты запросов, повторы, буферизацию и собственные слои. Пример трассировки есть в [tower_usage](examples/tower_usage.rs).

```rust,no_run
use tower::{Service, ServiceBuilder, ServiceExt};
use rust_mc_status::{McClient, McRetryPolicy, PingRequestTower};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), tower::BoxError> {
    let mut svc = ServiceBuilder::new()
        .buffer(64)                                      // Clone + параллельность
        .rate_limit(100, Duration::from_secs(1))         // 100 запросов/сек
        .retry(McRetryPolicy::new(3))                    // 3 попытки при таймауте/ошибке соединения
        .service(McClient::builder().build().into_service());

    svc.ready().await?;
    let resp = svc.call(PingRequestTower::java("127.0.0.1:25565")).await?;
    println!("{:.0} мс", resp.status.latency);
    Ok(())
}
```

### Кастомный Tower Layer

Реализуй `tower::Layer` для логирования, метрик или любого другого middleware:

```rust,no_run
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tower::{Layer, Service, ServiceBuilder};
use rust_mc_status::{McClient, McError, PingRequestTower, PingResponseTower};

#[derive(Clone)]
struct LogLayer;

impl<S> Layer<S> for LogLayer {
    type Service = LogService<S>;
    fn layer(&self, inner: S) -> LogService<S> { LogService { inner } }
}

#[derive(Clone)]
struct LogService<S> { inner: S }

impl<S> Service<PingRequestTower> for LogService<S>
where
    S: Service<PingRequestTower, Response = PingResponseTower, Error = McError> + Send,
    S::Future: Send + 'static,
{
    type Response = PingResponseTower;
    type Error    = McError;
    type Future   = Pin<Box<dyn Future<Output = Result<PingResponseTower, McError>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), McError>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: PingRequestTower) -> Self::Future {
        println!("→ {}", req.address);
        let fut = self.inner.call(req);
        Box::pin(async move {
            let resp = fut.await?;
            println!("{:.0} мс", resp.status.latency);
            Ok(resp)
        })
    }
}

// Использование
fn main() {
    let _svc = ServiceBuilder::new()
        .layer(LogLayer)
        .service(McClient::builder().build().into_service());
}
```

## Поддержка SRV-записей

При пинге Java-сервера **без явного порта** библиотека запрашивает `_minecraft._tcp.{hostname}`. TTL кэша SRV составляет пять минут. Укажите известный порт, чтобы пропустить SRV. См. [ограничения резолвера](ROADMAP.ru.md).

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    // Замените localhost доменом со своей SRV-записью
    let status = client.java("localhost").await?;

    // Явный порт — SRV-запрос пропускается
    let status = client.java("127.0.0.1:25565").await?;
    Ok(())
}
```

## Форматирование MOTD

```rust,no_run
use rust_mc_status::McClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();
    use rust_mc_status::strip_formatting;

    let raw = "§aHypixel §c[1.8/1.21]";
    println!("{}", strip_formatting(raw)); // "Hypixel [1.8/1.21]"

    // Или через метод обёртки
    let status = client.java("127.0.0.1:25565").await?;
    println!("{}", status.motd_clean()); // тот же результат
    Ok(())
}
```

## Примеры

| Пример | Описание |
|---|---|
| [status](examples/status.rs) | Число игроков, версия и задержка для указанного Java-сервера |
| `quickstart` | Локальный стенд Java и кэш ответов |
| `status_json` | Один JSON-объект для указанного адреса Java |
| `basic_usage` | Базовый API: фасад, типизированный статус, таймаут на запрос, сериализация |
| `advanced_usage` | Массовые запросы, плагины, моды, сохранение favicon |
| `cache_management` | Статистика LRU-кэша, cold/warm замеры, `clear_caches()` |
| `tower_usage` | Tower middleware: rate limiting, retry, buffer, кастомный Layer |
| `proxy_usage` | SOCKS5, HTTP CONNECT (`--features proxy`) |

Часть старых примеров содержит публичные адреса. Перед запуском замените их адресами своих серверов. Проверить сборку без сетевых пингов можно так.

```bash
cargo check --examples
cargo check --example tower_usage --features tower
cargo check --example proxy_usage --features proxy
```

## Справочник API

### Builder-методы `McClient`

| Метод | Описание |
|---|---|
| `McClient::builder().build()` | Настройки по умолчанию (10 с таймаут, 10 параллельных, 1024 кэш) |
| `timeout(Duration)` | Глобальный таймаут запроса |
| `max_parallel(usize)` | Максимум параллельных пингов в `ping_many` |
| `dns_cache_size(usize)` | Ёмкость LRU-кэша для DNS и SRV |
| `into_service()` *(tower)* | Преобразовать в `McService` для Tower middleware |

### Методы пинга

| Метод | Возвращает | Примечание |
|---|---|---|
| `client.java(addr)` | `JavaPingBuilder` | Поддерживает `.timeout(d).await` |
| `client.bedrock(addr)` | `BedrockPingBuilder` | Поддерживает `.timeout(d).await` |
| `client.server(addr, edition)` | `ServerPingBuilder` | Рантайм-редакция; `.is_online().await` |
| `client.ping_many(&[ServerInfo])` | `Vec<(ServerInfo, Result<ServerStatus>)>` | Параллельный батч |
| `ping_java(addr)` | `Result<JavaServerStatus>` | Глобальный клиент, без настройки |
| `ping_bedrock(addr)` | `Result<BedrockServerStatus>` | Глобальный клиент, без настройки |

### Tower-типы *(feature = "tower")*

| Тип | Описание |
|---|---|
| `McService` | `tower::Service<PingRequestTower>` — обёртка над `McClient` |
| `McRetryPolicy` | Retry при `Timeout` / `NetworkError::Connection`; настраиваемое число попыток |
| `PingRequestTower` | Тип запроса с конструкторами `.java(addr)` / `.bedrock(addr)` |
| `PingResponseTower` | Ответ, содержащий `status: ServerStatus` |

### Методы `JavaServerStatus`

`is_cached()`, `motd()`, `motd_clean()`, `version()`, `players_online()`, `players_max()`, `display_players()`, `favicon()`, `save_favicon(path)`, `ip()`, `port()`, `hostname()`, `latency_ms()`, `is_online()`, `raw()`

### Методы `BedrockServerStatus`

`is_cached()`, `motd()`, `motd_clean()`, `motd2()`, `motd2_clean()`, `edition()`, `version()`, `players_online()`, `players_max()`, `display_players()`, `game_mode()`, `ip()`, `port()`, `hostname()`, `latency_ms()`, `is_online()`, `raw()`

### Утилиты

| Функция | Описание |
|---|---|
| `strip_formatting(s)` | Убрать `§X`-коды Minecraft, схлопнуть пробелы |
| `truncate_str(s, n)` | Обрезать до `n` Unicode-символов (без паник) |

### Методы кэша (все `async`)

`cache_stats().await`, `clear_caches().await`, `clear_response_cache().await`

## Обработка ошибок

```rust,no_run
use rust_mc_status::{McClient, McError, NetworkError, StatusExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = McClient::builder().build();

    match client.java("127.0.0.1:25565").await {
        Ok(s) => println!("онлайн: {}", s.display_players()),
        Err(McError::Network(NetworkError::Timeout)) => println!("таймаут"),
        Err(McError::Network(NetworkError::Dns(msg))) => println!("DNS: {}", msg),
        Err(McError::Network(NetworkError::Connection(msg))) => println!("соединение: {}", msg),
        Err(e) => println!("ошибка: {}", e),
    }
    Ok(())
}
```

## Реализация и лицензия

Клиент использует TCP_NODELAY для Java, UDP для Bedrock и SmallVec для коротких списков игроков, плагинов и модов.

[Изменения](CHANGELOG.md) · [Планы](ROADMAP.ru.md) · [MIT](LICENSE) © 2026 NameOfShadow
