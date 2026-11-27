//! Приклади дотримання та порушення правил оформлення програмного коду в Rust.
//!
//! Модуль містить два розділи:
//! - [`bad_style`] — демонстрація типових порушень конвенцій RFC 430, магічних чисел
//!   та небезпечної обробки помилок;
//! - [`idiomatic_style`] — ідіоматичні реалізації відповідно до Rust API Guidelines,
//!   з документаційними коментарями, doc-тестами, патерном Newtype і типізованою
//!   обробкою помилок.

/// Приклади неідіоматичного коду з типовими порушеннями стилю.
#[allow(
    non_camel_case_types,
    dead_code,
    clippy::needless_bool,
    clippy::needless_return,
    clippy::missing_errors_doc
)]
pub mod bad_style {
    /// Порушення регістру типу (`userAccount`), скорочені імена полів та магічні числа.
    pub struct userAccount {
        pub id: i32,
        pub u_name: String,
        /// 1 — активний, 2 — заблокований, 3 — очікує підтвердження.
        pub st: i32,
    }

    /// Неідіоматичний умовний вираз замість прямого булевого порівняння.
    pub fn chk_status(u: &userAccount) -> bool {
        if u.st == 1 {
            return true;
        } else {
            return false;
        }
    }

    /// Надмірне використання примітивних типів: порядок параметрів легко переплутати.
    pub fn format_connection_raw(host: &str, port: u16, timeout_sec: u32) -> String {
        format!("{host}:{port} (timeout={timeout_sec}s)")
    }

    /// Небезпечне розбирання порту з аварійним завершенням через `unwrap()`.
    pub fn parse_port_unsafe(raw: &str) -> u16 {
        raw.trim().parse::<u16>().unwrap()
    }
}

/// Ідіоматичні приклади оформлення програмного коду мовою Rust.
pub mod idiomatic_style {
    use std::fmt;
    use std::fs;
    use std::num::ParseIntError;
    use std::path::Path;
    use std::time::Duration;

    /// Максимально допустимий розмір буфера телеметрії в байтах.
    pub const MAX_BUFFER_SIZE: usize = 64 * 1024;

    /// Статус облікового запису користувача системи.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum UserStatus {
        /// Обліковий запис активний і має доступ до системи.
        Active,
        /// Обліковий запис заблоковано адміністратором.
        Banned,
        /// Обліковий запис очікує підтвердження.
        Pending,
    }

    /// Профіль користувача зі строгою типізацією полів.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UserAccount {
        /// Унікальний числовий ідентифікатор користувача.
        pub id: u64,
        /// Ім'я користувача в системі.
        pub username: String,
        /// Поточний статус облікового запису.
        pub status: UserStatus,
    }

    impl UserAccount {
        /// Повертає `true`, якщо обліковий запис перебуває в активному стані.
        ///
        /// # Examples
        ///
        /// ```
        /// use rust_code_conventions::idiomatic_style::{UserAccount, UserStatus};
        ///
        /// let account = UserAccount {
        ///     id: 1,
        ///     username: String::from("chmut_yevhen"),
        ///     status: UserStatus::Active,
        /// };
        /// assert!(account.is_active());
        /// ```
        #[must_use]
        pub fn is_active(&self) -> bool {
            matches!(self.status, UserStatus::Active)
        }
    }

    /// Типізований інтервал очікування з'єднання (патерн Newtype).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Timeout(pub Duration);

    /// Цільова адреса мережевого з'єднання.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ConnectionTarget<'a> {
        /// Локальний вузол із заданим портом.
        Localhost(u16),
        /// Віддалений вузол із назвою хоста та портом.
        Remote(&'a str, u16),
    }

    /// Форматує рядок підключення з використанням виразних доменних типів.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    /// use rust_code_conventions::idiomatic_style::{
    ///     format_endpoint, ConnectionTarget, Timeout,
    /// };
    ///
    /// let target = ConnectionTarget::Remote("api.nure.ua", 443);
    /// let endpoint = format_endpoint(target, Timeout(Duration::from_secs(5)));
    /// assert_eq!(endpoint, "api.nure.ua:443 (timeout=5s)");
    /// ```
    #[must_use]
    pub fn format_endpoint(target: ConnectionTarget<'_>, timeout: Timeout) -> String {
        match target {
            ConnectionTarget::Localhost(port) => {
                format!("127.0.0.1:{port} (timeout={}s)", timeout.0.as_secs())
            }
            ConnectionTarget::Remote(host, port) => {
                format!("{host}:{port} (timeout={}s)", timeout.0.as_secs())
            }
        }
    }

    /// Помилки перевірки корисного навантаження пакета.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PayloadError {
        /// Дані відсутні (`None`).
        MissingData,
        /// Масив байтів порожній.
        EmptyPayload,
        /// Розмір перевищує константу [`MAX_BUFFER_SIZE`].
        TooLarge(usize),
    }

    impl fmt::Display for PayloadError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::MissingData => write!(f, "відсутні дані пакета"),
                Self::EmptyPayload => write!(f, "порожнє корисне навантаження"),
                Self::TooLarge(size) => {
                    write!(f, "перевищено ліміт буфера: {size} > {MAX_BUFFER_SIZE}")
                }
            }
        }
    }

    impl std::error::Error for PayloadError {}

    /// Перевіряє коректність корисного навантаження та повертає його довжину в байтах.
    ///
    /// Демонструє рекомендоване форматування конструкції `match` із вартовими умовами
    /// та завершальними комами відповідно до стандартів `rustfmt`.
    ///
    /// # Errors
    ///
    /// Повертає [`PayloadError::MissingData`], якщо передано `None`,
    /// [`PayloadError::EmptyPayload`] для порожнього зрізу або
    /// [`PayloadError::TooLarge`] у разі перевищення [`MAX_BUFFER_SIZE`].
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_code_conventions::idiomatic_style::{process_payload, PayloadError};
    ///
    /// assert_eq!(process_payload(Some(b"audio")), Ok(5));
    /// assert_eq!(process_payload(Some(b"")), Err(PayloadError::EmptyPayload));
    /// assert_eq!(process_payload(None), Err(PayloadError::MissingData));
    /// ```
    pub fn process_payload(data: Option<&[u8]>) -> Result<usize, PayloadError> {
        match data {
            Some([]) => Err(PayloadError::EmptyPayload),
            Some(bytes) if bytes.len() > MAX_BUFFER_SIZE => {
                Err(PayloadError::TooLarge(bytes.len()))
            }
            Some(bytes) => Ok(bytes.len()),
            None => Err(PayloadError::MissingData),
        }
    }

    /// Помилки читання та розбирання конфігурації сервера.
    #[derive(Debug)]
    pub enum ConfigError {
        /// Помилка введення-виведення під час читання файлу.
        Io(std::io::Error),
        /// Відсутнє або порожнє поле хоста.
        MissingHost,
        /// Некоректний формат номера порту.
        InvalidPort(ParseIntError),
    }

    impl fmt::Display for ConfigError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Io(err) => write!(f, "помилка читання файлу: {err}"),
                Self::MissingHost => write!(f, "у конфігурації не задано хост"),
                Self::InvalidPort(err) => write!(f, "некоректний номер порту: {err}"),
            }
        }
    }

    impl std::error::Error for ConfigError {}

    /// Параметри мережевої конфігурації сервера.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ServerConfig {
        /// Доменне ім'я або IP-адреса сервера.
        pub host: String,
        /// Номер TCP-порту.
        pub port: u16,
    }

    /// Розбирає текстову конфігурацію формату `host:port` без використання `unwrap()`.
    ///
    /// # Errors
    ///
    /// Повертає [`ConfigError::MissingHost`] або [`ConfigError::InvalidPort`] за
    /// некоректного формату вхідного рядка.
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_code_conventions::idiomatic_style::{parse_server_config, ServerConfig};
    ///
    /// let cfg = parse_server_config("localhost:8080")?;
    /// assert_eq!(cfg, ServerConfig {
    ///     host: String::from("localhost"),
    ///     port: 8080,
    /// });
    /// # Ok::<(), rust_code_conventions::idiomatic_style::ConfigError>(())
    /// ```
    pub fn parse_server_config(content: &str) -> Result<ServerConfig, ConfigError> {
        let trimmed = content.trim();
        let (host, port_str) = trimmed.split_once(':').ok_or(ConfigError::MissingHost)?;
        if host.is_empty() {
            return Err(ConfigError::MissingHost);
        }
        let port = port_str.parse::<u16>().map_err(ConfigError::InvalidPort)?;
        Ok(ServerConfig {
            host: host.to_owned(),
            port,
        })
    }

    /// Зчитує файл конфігурації та піднімає помилки вгору оператором `?`.
    ///
    /// # Errors
    ///
    /// Повертає [`ConfigError::Io`], якщо файл недоступний, або помилку розбирання.
    pub fn read_server_config(path: &Path) -> Result<ServerConfig, ConfigError> {
        let content = fs::read_to_string(path).map_err(ConfigError::Io)?;
        parse_server_config(&content)
    }

    /// Обчислює площу прямокутника з контролем переповнення.
    ///
    /// # Panics
    ///
    /// Панікує, якщо добуток перевищує межу типу `u32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_code_conventions::idiomatic_style::calculate_area;
    ///
    /// assert_eq!(calculate_area(5, 10), 50);
    /// ```
    #[must_use]
    pub fn calculate_area(width: u32, height: u32) -> u32 {
        width
            .checked_mul(height)
            .expect("переповнення типу u32 під час обчислення площі")
    }

    /// Демонструє обов'язкову конвенцію коментаря `// SAFETY:` перед блоком `unsafe`.
    #[must_use]
    pub fn read_first_byte(slice: &[u8]) -> Option<u8> {
        if slice.is_empty() {
            return None;
        }
        // SAFETY: вище гарантовано, що зріз непорожній (`slice.len() >= 1`), тому
        // вказівник `slice.as_ptr()` є валідним, вирівняним і вказує на ініціалізований байт.
        let first = unsafe { *slice.as_ptr() };
        Some(first)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use crate::bad_style::{chk_status, format_connection_raw, parse_port_unsafe, userAccount};
    use crate::idiomatic_style::{
        calculate_area, format_endpoint, parse_server_config, process_payload, read_first_byte,
        read_server_config, ConfigError, ConnectionTarget, PayloadError, ServerConfig, Timeout,
        UserAccount, UserStatus, MAX_BUFFER_SIZE,
    };

    #[test]
    fn user_status_matches_legacy_behavior() {
        let legacy = userAccount {
            id: 7,
            u_name: String::from("worker_1"),
            st: 1,
        };
        let idiomatic = UserAccount {
            id: 7,
            username: String::from("worker_1"),
            status: UserStatus::Active,
        };

        assert_eq!(chk_status(&legacy), idiomatic.is_active());
    }

    #[test]
    fn endpoint_formatting_matches_newtype_and_raw() {
        let raw = format_connection_raw("127.0.0.1", 5432, 10);
        let typed = format_endpoint(
            ConnectionTarget::Localhost(5432),
            Timeout(Duration::from_secs(10)),
        );
        assert_eq!(raw, typed);
    }

    #[test]
    fn payload_validation_handles_boundaries() {
        assert_eq!(process_payload(None), Err(PayloadError::MissingData));
        assert_eq!(process_payload(Some(&[])), Err(PayloadError::EmptyPayload));
        assert_eq!(process_payload(Some(&[1, 2, 3])), Ok(3));

        let oversized = vec![0_u8; MAX_BUFFER_SIZE + 1];
        assert_eq!(
            process_payload(Some(&oversized)),
            Err(PayloadError::TooLarge(MAX_BUFFER_SIZE + 1))
        );
    }

    #[test]
    fn config_parsing_avoids_panics() {
        assert_eq!(parse_port_unsafe("8080"), 8080);

        let parsed = parse_server_config("api.local:8080");
        assert!(matches!(parsed, Ok(ServerConfig { port: 8080, .. })));
        assert!(matches!(
            parse_server_config(":8080"),
            Err(ConfigError::MissingHost)
        ));
        assert!(matches!(
            parse_server_config("api.local:invalid"),
            Err(ConfigError::InvalidPort(_))
        ));
        assert!(matches!(
            read_server_config(Path::new("/nonexistent/notes-on-walk.cfg")),
            Err(ConfigError::Io(_))
        ));
    }

    #[test]
    fn safety_and_area_examples_work() {
        assert_eq!(calculate_area(4, 12), 48);
        assert_eq!(read_first_byte(&[]), None);
        assert_eq!(read_first_byte(b"Rust"), Some(b'R'));
    }
}
