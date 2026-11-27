//! Практична демонстрація трьох методів рефакторингу з каталогу Мартіна Фаулера
//! мовою програмування Rust у предметній області польового журналу «Notes-On-Walk»:
//!
//! 1. [`replace_temp_with_query`] — Replace Temp with Query (Заміна тимчасової змінної запитом, с. 81);
//! 2. [`replace_data_value_with_object`] — Replace Data Value with Object (Заміна простого значення даних об'єктом, с. 117);
//! 3. [`replace_conditional_with_polymorphism`] — Replace Conditional with Polymorphism
//!    (Заміна умовної логіки поліморфізмом, с. 167).

/// Максимально допустима тривалість одного голосового запису (60 с, вимога FE-16).
pub const MAX_RECORDING_DURATION_MS: u64 = 60_000;

/// Метод 1: Replace Temp with Query (Заміна тимчасової змінної запитом).
///
/// Заміна ланцюжка проміжних тимчасових змінних всередині одного методу на
/// повторно використовувані методи-запити структури `FieldLogDraft`.
pub mod replace_temp_with_query {
    use crate::MAX_RECORDING_DURATION_MS;

    /// Код до рефакторингу: проміжні обчислення збережені в локальних тимчасових
    /// змінних усередині `build_summary`, що унеможливлює їхнє повторне використання.
    pub mod before {
        use super::MAX_RECORDING_DURATION_MS;

        /// Чернетка польового голосового запису журналу робіт.
        #[derive(Debug, Clone)]
        pub struct FieldLogDraft<'a> {
            pub worker: &'a str,
            pub duration_ms: u64,
            pub noise_db: f32,
            pub transcript: &'a str,
        }

        impl FieldLogDraft<'_> {
            /// Формує підсумковий рядок журналу з використанням набору тимчасових змінних.
            ///
            /// # Errors
            ///
            /// Повертає помилку за некоректної тривалості або порожньої транскрипції.
            pub fn build_summary(&self) -> Result<String, &'static str> {
                if self.duration_ms == 0 || self.duration_ms > MAX_RECORDING_DURATION_MS {
                    return Err("тривалість запису поза межами 1..60000 мс");
                }
                let cleaned = self.transcript.trim();
                if cleaned.is_empty() {
                    return Err("порожній текст транскрипції");
                }

                // Ланцюжок тимчасових змінних, прив'язаних до одного методу
                let clamped_noise = self.noise_db.clamp(30.0, 110.0);
                let penalty = (clamped_noise - 30.0) / 100.0;
                let confidence = (1.0 - penalty).clamp(0.15, 0.99);

                let lower = cleaned.to_lowercase();
                let priority = if lower.contains("аварія") || lower.contains("витік") {
                    "CRITICAL"
                } else if lower.contains("пошкодження") || confidence < 0.50 {
                    "HIGH"
                } else {
                    "NORMAL"
                };

                let review_flag = if priority != "NORMAL" || confidence < 0.65 {
                    " [ПЕРЕВІРКА]"
                } else {
                    ""
                };

                Ok(format!(
                    "[{priority}] {} (довіра: {:.0}%){review_flag}: {cleaned}",
                    self.worker,
                    confidence * 100.0
                ))
            }
        }
    }

    /// Код після рефакторингу: кожне тимчасове обчислення винесено у власний
    /// метод-запит (`confidence`, `priority`, `requires_manager_review`).
    pub mod after {
        use super::MAX_RECORDING_DURATION_MS;

        /// Чернетка польового голосового запису з методами-запитами замість тимчасових змінних.
        #[derive(Debug, Clone)]
        pub struct FieldLogDraft<'a> {
            pub worker: &'a str,
            pub duration_ms: u64,
            pub noise_db: f32,
            pub transcript: &'a str,
        }

        impl FieldLogDraft<'_> {
            /// Запит: обчислює коефіцієнт достовірності розпізнавання за рівнем шуму (дБ).
            #[must_use]
            pub fn confidence(&self) -> f32 {
                let penalty = (self.noise_db.clamp(30.0, 110.0) - 30.0) / 100.0;
                (1.0 - penalty).clamp(0.15, 0.99)
            }

            /// Запит: визначає пріоритет запису на основі змісту транскрипції та достовірності.
            #[must_use]
            pub fn priority(&self) -> &'static str {
                let lower = self.transcript.trim().to_lowercase();
                if lower.contains("аварія") || lower.contains("витік") {
                    "CRITICAL"
                } else if lower.contains("пошкодження") || self.confidence() < 0.50 {
                    "HIGH"
                } else {
                    "NORMAL"
                }
            }

            /// Запит: чи потребує чернетка обов'язкової перевірки менеджером.
            #[must_use]
            pub fn requires_manager_review(&self) -> bool {
                self.priority() != "NORMAL" || self.confidence() < 0.65
            }

            /// Формує підсумковий рядок журналу, звертаючись до методів-запитів.
            ///
            /// # Errors
            ///
            /// Повертає помилку за некоректної тривалості або порожньої транскрипції.
            pub fn build_summary(&self) -> Result<String, &'static str> {
                if self.duration_ms == 0 || self.duration_ms > MAX_RECORDING_DURATION_MS {
                    return Err("тривалість запису поза межами 1..60000 мс");
                }
                let cleaned = self.transcript.trim();
                if cleaned.is_empty() {
                    return Err("порожній текст транскрипції");
                }
                let review_flag = if self.requires_manager_review() {
                    " [ПЕРЕВІРКА]"
                } else {
                    ""
                };
                Ok(format!(
                    "[{}] {} (довіра: {:.0}%){review_flag}: {cleaned}",
                    self.priority(),
                    self.worker,
                    self.confidence() * 100.0
                ))
            }
        }
    }
}

/// Метод 2: Replace Data Value with Object (Заміна простого значення даних об'єктом).
///
/// Заміна нетипізованих примітивних полів у структурі голосового пакета на
/// окремі доменні об'єкти-значення (`DeviceSerial`, `RecordingDuration`, `GeoPoint`)
/// із власною валідацією та поведінкою.
pub mod replace_data_value_with_object {
    use crate::MAX_RECORDING_DURATION_MS;

    /// Код до рефакторингу: усі характеристики голосового пакета зберігаються
    /// як прості примітиви, через що перевірки й форматування розпорошені по функціях.
    pub mod before {
        use super::MAX_RECORDING_DURATION_MS;

        /// Голосовий пакет, представлений простими примітивними полями без інваріантів.
        #[derive(Debug, Clone)]
        pub struct RawVoicePacket {
            pub device_code: String,
            pub duration_ms: u64,
            pub latitude: f64,
            pub longitude: f64,
        }

        /// Перевіряє примітивні поля вручну та формує аудиторський рядок пакета.
        ///
        /// # Errors
        ///
        /// Повертає помилку за некоректного коду пульта, тривалості чи GPS-координат.
        pub fn format_audit_line(
            packet: &RawVoicePacket,
            sample_rate_hz: u32,
        ) -> Result<String, &'static str> {
            let normalized_code = packet.device_code.trim().to_uppercase();
            if !normalized_code.starts_with("RPI-") || normalized_code.len() < 6 {
                return Err("некоректний серійний код IoT-пульта");
            }
            if packet.duration_ms == 0 || packet.duration_ms > MAX_RECORDING_DURATION_MS {
                return Err("тривалість запису поза межами 1..60000 мс");
            }
            if !(-90.0..=90.0).contains(&packet.latitude)
                || !(-180.0..=180.0).contains(&packet.longitude)
            {
                return Err("координати поза допустимими межами");
            }
            let pcm_bytes = packet.duration_ms * u64::from(sample_rate_hz) * 2 / 1000;
            Ok(format!(
                "device={normalized_code} dur={}ms pcm={pcm_bytes}B gps=({:.4},{:.4})",
                packet.duration_ms, packet.latitude, packet.longitude
            ))
        }

        /// Окрема перевірка належності координат до прямокутної зони майданчика
        /// змушена знову валідувати ті самі сирі числа `latitude` і `longitude`.
        ///
        /// # Errors
        ///
        /// Повертає помилку, якщо координати виходять за географічні межі.
        pub fn is_within_site_bounds(
            packet: &RawVoicePacket,
            lat_range: (f64, f64),
            lon_range: (f64, f64),
        ) -> Result<bool, &'static str> {
            if !(-90.0..=90.0).contains(&packet.latitude)
                || !(-180.0..=180.0).contains(&packet.longitude)
            {
                return Err("координати поза допустимими межами");
            }
            Ok(packet.latitude >= lat_range.0
                && packet.latitude <= lat_range.1
                && packet.longitude >= lon_range.0
                && packet.longitude <= lon_range.1)
        }
    }

    /// Код після рефакторингу: кожне просте значення даних перетворено на
    /// самостійний об'єкт-значення з інкапсульованими інваріантами та методами.
    pub mod after {
        use super::MAX_RECORDING_DURATION_MS;

        /// Доменний об'єкт серійного номера IoT-пульта (нормалізований формат `RPI-...`).
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct DeviceSerial(String);

        impl DeviceSerial {
            /// Створює валідований серійний номер у верхньому регістрі.
            ///
            /// # Errors
            ///
            /// Повертає помилку, якщо код не починається з `RPI-` або занадто короткий.
            pub fn new(raw: &str) -> Result<Self, &'static str> {
                let normalized = raw.trim().to_uppercase();
                if !normalized.starts_with("RPI-") || normalized.len() < 6 {
                    return Err("некоректний серійний код IoT-пульта");
                }
                Ok(Self(normalized))
            }

            /// Повертає рядок нормалізованого серійного номера.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        /// Доменний об'єкт тривалості аудіозапису з контролем обмеження FE-16.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct RecordingDuration(u64);

        impl RecordingDuration {
            /// Створює тривалість із гарантією належності діапазону `1..=60000` мс.
            ///
            /// # Errors
            ///
            /// Повертає помилку за нульової або надмірної тривалості.
            pub fn new(ms: u64) -> Result<Self, &'static str> {
                if ms == 0 || ms > MAX_RECORDING_DURATION_MS {
                    return Err("тривалість запису поза межами 1..60000 мс");
                }
                Ok(Self(ms))
            }

            /// Повертає тривалість у мілісекундах.
            #[must_use]
            pub const fn as_ms(self) -> u64 {
                self.0
            }

            /// Розраховує очікуваний розмір 16-бітного моно-аудіопотоку PCM у байтах.
            #[must_use]
            pub const fn pcm_bytes(self, sample_rate_hz: u32) -> u64 {
                self.0 * (sample_rate_hz as u64) * 2 / 1000
            }
        }

        /// Доменний об'єкт географічної точки з перевіркою діапазонів координат.
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct GeoPoint {
            latitude: f64,
            longitude: f64,
        }

        impl GeoPoint {
            /// Створює точку з перевіркою широти (`-90..=90`) та довготи (`-180..=180`).
            ///
            /// # Errors
            ///
            /// Повертає помилку за виходу координат за географічні межі.
            pub fn new(latitude: f64, longitude: f64) -> Result<Self, &'static str> {
                if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
                    return Err("координати поза допустимими межами");
                }
                Ok(Self {
                    latitude,
                    longitude,
                })
            }

            /// Перевіряє належність точки до заданих меж будівельного майданчика.
            #[must_use]
            pub fn is_within_bounds(self, lat_range: (f64, f64), lon_range: (f64, f64)) -> bool {
                self.latitude >= lat_range.0
                    && self.latitude <= lat_range.1
                    && self.longitude >= lon_range.0
                    && self.longitude <= lon_range.1
            }

            /// Форматує координати з точністю до 4 знаків після коми.
            #[must_use]
            pub fn format_coords(self) -> String {
                format!("({:.4},{:.4})", self.latitude, self.longitude)
            }
        }

        /// Голосовий пакет, складений із типізованих доменних об'єктів-значень.
        #[derive(Debug, Clone, PartialEq)]
        pub struct VoicePacket {
            pub device: DeviceSerial,
            pub duration: RecordingDuration,
            pub location: GeoPoint,
        }

        impl VoicePacket {
            /// Формує аудиторський рядок без повторних перевірок — усі інваріанти вже доведені.
            #[must_use]
            pub fn format_audit_line(&self, sample_rate_hz: u32) -> String {
                format!(
                    "device={} dur={}ms pcm={}B gps={}",
                    self.device.as_str(),
                    self.duration.as_ms(),
                    self.duration.pcm_bytes(sample_rate_hz),
                    self.location.format_coords(),
                )
            }
        }
    }
}

/// Метод 3: Replace Conditional with Polymorphism (Заміна умовної логіки поліморфізмом).
///
/// Усунення дубльованих розгалужень за рядковим типом пристрою шляхом введення
/// трейту [`after::FieldDevice`] та поліморфних реалізацій для кожної моделі.
pub mod replace_conditional_with_polymorphism {
    /// Код до рефакторингу: логіка розрахунку витрат батареї та критичного порогу
    /// розкидана по кількох конструкціях `match` на основі рядкового коду типу.
    pub mod before {
        /// Сирі телеметричні дані пристрою із рядковим маркером моделі.
        #[derive(Debug, Clone)]
        pub struct RawDeviceTelemetry {
            pub device_kind: String,
            pub battery_percent: u8,
            pub recording_secs: u32,
            pub temperature_c: i16,
        }

        /// Оцінює витрату заряду батареї залежно від моделі пристрою.
        #[must_use]
        pub fn estimate_drain_percent(telemetry: &RawDeviceTelemetry) -> u8 {
            let cold_factor = u32::from(telemetry.temperature_c < 0);
            let drain = match telemetry.device_kind.as_str() {
                "ptt_v1" => (telemetry.recording_secs / 15) + 1 + cold_factor * 2,
                "ptt_v2_rugged" => (telemetry.recording_secs / 30) + 1 + cold_factor,
                "mobile_gateway" => (telemetry.recording_secs / 20) + 2 + cold_factor,
                _ => (telemetry.recording_secs / 10) + 2,
            };
            u8::try_from(drain).unwrap_or(u8::MAX)
        }

        /// Перевіряє критичний рівень заряду через повторне розгалуження за `device_kind`.
        #[must_use]
        pub fn is_battery_critical(telemetry: &RawDeviceTelemetry) -> bool {
            let threshold = match telemetry.device_kind.as_str() {
                "ptt_v1" => 20,
                "ptt_v2_rugged" => 10,
                "mobile_gateway" => 15,
                _ => 25,
            };
            telemetry.battery_percent <= threshold
        }

        /// Формує діагностичний статус пристрою з третім розгалуженням за `device_kind`.
        #[must_use]
        pub fn build_health_status(telemetry: &RawDeviceTelemetry) -> String {
            let label = match telemetry.device_kind.as_str() {
                "ptt_v1" => "IoT-пульт v1",
                "ptt_v2_rugged" => "Захищений IoT-пульт v2",
                "mobile_gateway" => "Мобільний шлюз",
                _ => "Невідомий пристрій",
            };
            let drain = estimate_drain_percent(telemetry);
            let remaining = telemetry.battery_percent.saturating_sub(drain);
            let state = if is_battery_critical(telemetry) {
                "УВАГА: низький заряд"
            } else {
                "НОРМА"
            };
            format!("{label} | залишок: {remaining}% | стан: {state}")
        }
    }

    /// Код після рефакторингу: кожна модель пристрою реалізує спільний трейт
    /// `FieldDevice`, що усуває дубльовані розгалуження й відповідає принципу Open/Closed.
    pub mod after {
        /// Поліморфний інтерфейс апаратного пристрою польового журналу.
        pub trait FieldDevice {
            /// Людиночитана назва моделі пристрою.
            fn label(&self) -> &'static str;

            /// Прогнозована витрата заряду батареї (%) за сесію запису.
            fn estimate_drain_percent(&self, recording_secs: u32, temperature_c: i16) -> u8;

            /// Поріг критичного заряду батареї (%).
            fn critical_threshold(&self) -> u8;

            /// Перевіряє, чи досягнуто критичного рівня заряду.
            fn is_battery_critical(&self, battery_percent: u8) -> bool {
                battery_percent <= self.critical_threshold()
            }
        }

        /// Базовий IoT-пульт першого покоління на базі Raspberry Pi.
        pub struct PttControllerV1;

        impl FieldDevice for PttControllerV1 {
            fn label(&self) -> &'static str {
                "IoT-пульт v1"
            }

            fn estimate_drain_percent(&self, recording_secs: u32, temperature_c: i16) -> u8 {
                let cold_penalty = u32::from(temperature_c < 0) * 2;
                u8::try_from((recording_secs / 15) + 1 + cold_penalty).unwrap_or(u8::MAX)
            }

            fn critical_threshold(&self) -> u8 {
                20
            }
        }

        /// Захищений промисловий IoT-пульт другого покоління зі зниженим енергоспоживанням.
        pub struct RuggedPttControllerV2;

        impl FieldDevice for RuggedPttControllerV2 {
            fn label(&self) -> &'static str {
                "Захищений IoT-пульт v2"
            }

            fn estimate_drain_percent(&self, recording_secs: u32, temperature_c: i16) -> u8 {
                let cold_penalty = u32::from(temperature_c < 0);
                u8::try_from((recording_secs / 30) + 1 + cold_penalty).unwrap_or(u8::MAX)
            }

            fn critical_threshold(&self) -> u8 {
                10
            }
        }

        /// Мобільний шлюз Android для синхронізації аудіо, QR-кодів і фото.
        pub struct MobileGateway;

        impl FieldDevice for MobileGateway {
            fn label(&self) -> &'static str {
                "Мобільний шлюз"
            }

            fn estimate_drain_percent(&self, recording_secs: u32, temperature_c: i16) -> u8 {
                let cold_penalty = u32::from(temperature_c < 0);
                u8::try_from((recording_secs / 20) + 2 + cold_penalty).unwrap_or(u8::MAX)
            }

            fn critical_threshold(&self) -> u8 {
                15
            }
        }

        /// Формує діагностичний статус без жодного умовного оператора за типом пристрою.
        #[must_use]
        pub fn build_health_status(
            device: &dyn FieldDevice,
            battery_percent: u8,
            recording_secs: u32,
            temperature_c: i16,
        ) -> String {
            let drain = device.estimate_drain_percent(recording_secs, temperature_c);
            let remaining = battery_percent.saturating_sub(drain);
            let state = if device.is_battery_critical(battery_percent) {
                "УВАГА: низький заряд"
            } else {
                "НОРМА"
            };
            format!("{} | залишок: {remaining}% | стан: {state}", device.label())
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::replace_conditional_with_polymorphism::{
        after as poly_after, before as poly_before,
    };
    use crate::replace_data_value_with_object::{after as val_after, before as val_before};
    use crate::replace_temp_with_query::{after as query_after, before as query_before};

    #[test]
    fn replace_temp_with_query_preserves_behavior() {
        let cases = [
            ("Петренко", 12_000, 45.0, "  Перевірено опору №4  "),
            (
                "Іваненко",
                30_000,
                95.0,
                "Виявлено витік мастила на вузлі Б",
            ),
            ("Сидоренко", 25_000, 72.0, "Пошкодження ізоляції кабелю"),
            ("Коваленко", 18_000, 68.0, "Плановий огляд щитка"),
            ("Петренко", 0, 40.0, "Нульова тривалість"),
            ("Петренко", 65_000, 40.0, "Перевищення таймера"),
            ("Петренко", 5_000, 40.0, "   "),
        ];

        for (worker, duration_ms, noise_db, transcript) in cases {
            let old_draft = query_before::FieldLogDraft {
                worker,
                duration_ms,
                noise_db,
                transcript,
            };
            let new_draft = query_after::FieldLogDraft {
                worker,
                duration_ms,
                noise_db,
                transcript,
            };
            assert_eq!(old_draft.build_summary(), new_draft.build_summary());
        }
    }

    #[test]
    fn replace_data_value_with_object_preserves_behavior() {
        let raw = val_before::RawVoicePacket {
            device_code: String::from(" rpi-04 "),
            duration_ms: 15_000,
            latitude: 49.9935,
            longitude: 36.2304,
        };
        let old_audit = val_before::format_audit_line(&raw, 16_000).expect("валідний пакет");
        let old_bounds = val_before::is_within_site_bounds(&raw, (49.9, 50.1), (36.1, 36.4))
            .expect("координати");

        let packet = val_after::VoicePacket {
            device: val_after::DeviceSerial::new(" rpi-04 ").expect("валідний серійний код"),
            duration: val_after::RecordingDuration::new(15_000).expect("валідна тривалість"),
            location: val_after::GeoPoint::new(49.9935, 36.2304).expect("валідні координати"),
        };
        assert_eq!(old_audit, packet.format_audit_line(16_000));
        assert_eq!(
            old_bounds,
            packet.location.is_within_bounds((49.9, 50.1), (36.1, 36.4))
        );

        // Перевірка інваріантів доменних об'єктів-значень
        assert!(val_after::DeviceSerial::new("BAD").is_err());
        assert!(val_after::RecordingDuration::new(0).is_err());
        assert!(val_after::RecordingDuration::new(65_000).is_err());
        assert!(val_after::GeoPoint::new(120.0, 36.0).is_err());
    }

    #[test]
    fn polymorphism_preserves_behavior_across_all_devices() {
        let devices: [(&str, &dyn poly_after::FieldDevice); 3] = [
            ("ptt_v1", &poly_after::PttControllerV1),
            ("ptt_v2_rugged", &poly_after::RuggedPttControllerV2),
            ("mobile_gateway", &poly_after::MobileGateway),
        ];

        for (kind, device) in devices {
            for (battery, secs, temp) in [(80, 45, 18), (15, 60, -8), (9, 30, -15)] {
                let raw = poly_before::RawDeviceTelemetry {
                    device_kind: String::from(kind),
                    battery_percent: battery,
                    recording_secs: secs,
                    temperature_c: temp,
                };
                let old_status = poly_before::build_health_status(&raw);
                let new_status = poly_after::build_health_status(device, battery, secs, temp);
                assert_eq!(old_status, new_status);
            }
        }
    }
}
