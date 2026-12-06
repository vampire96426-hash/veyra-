<div align="center">

<img src="assets/banner.jpg" alt="Veyra — Universal Game Overlay Translator" width="100%" />

<br />

<img src="assets/logo.png" alt="Veyra Logo" width="88" />

# VEYRA

**Универсальный игровой оверлей-переводчик нового поколения на Rust + Tauri v2**  
*Переводит любые игры в реальном времени — от Minecraft и RPG до визуальных новелл — без консоли, без DLL-инъекций и без обязательных API-ключей.*

<br />

[![Скачать Veyra для Windows (.exe)](https://img.shields.io/badge/⬇%20%20СКАЧАТЬ%20VEYRA%20ДЛЯ%20WINDOWS%20(.EXE)-10b981?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/vampire96426-hash/veyra-/releases/latest/download/Veyra-Setup.exe)
[![Все релизы](https://img.shields.io/badge/Страница%20релизов%20и%20SHA--256-6366f1?style=for-the-badge)](https://github.com/vampire96426-hash/veyra-/releases/latest)

<br />

[![Version](https://img.shields.io/badge/version-0.2.0-6366f1?style=flat-square)](CHANGELOG.md)
[![Rust](https://img.shields.io/badge/Rust-Tauri%20v2-10b981?style=flat-square&logo=rust)](src-tauri/Cargo.toml)
[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0ea5e9?style=flat-square&logo=windows)](#установка)
[![License](https://img.shields.io/badge/License-MIT-f59e0b?style=flat-square)](LICENSE)

</div>

---

## Почему Veyra?

Большинство игровых переводчиков на GitHub требуют ручной настройки Python, Tesseract, покупки API-ключей или внедряют DLL в процесс игры (риск бана античитом). **Veyra** решает все эти проблемы из коробки:

| Возможность | Veyra | Типичные аналоги |
| :--- | :---: | :---: |
| **Полноценный установщик Windows (`.exe`) без консоли** | ✅ | ❌ Часто скрипты Python |
| **0% DLL-инъекций (безопасно для античитов)** | ✅ | ⚠️ Иногда хуки памяти |
| **Работает сразу бесплатно без API-ключей** | ✅ Авто-каскад (Google / Bing / Яндекс / Lingva) | ❌ Нужен ключ DeepL/OpenAI |
| **Click-Through (клики мыши проходят сквозь текст)** | ✅ | ⚠️ Часто перекрывает клики |
| **Автоопределение игры по `.exe` и профили** | ✅ | ❌ Ручное переключение |
| **3 режима отображения (AR / VN Dock / Линза)** | ✅ | ⚠️ Один фиксированный бокс |
| **Встроенное автообновление по HTTPS + SHA-256** | ✅ | ❌ Ручная переустановка |
| **Офлайн OCR без установки сторонних бинарников** | ✅ Встроенный Windows Media OCR | ❌ Нужен Tesseract |

---

## Скриншоты интерфейса

<div align="center">
  <img src="assets/dashboard-preview.png" alt="Панель управления Veyra" width="92%" />
  <br />
  <sub><b>Панель управления:</b> 3-шаговый быстрый старт, выбор процесса, 16:9 редактор зон и живой тест перевода</sub>
  <br /><br />
  <img src="assets/overlay-preview.png" alt="Интерактивный оверлей Veyra" width="92%" />
  <br />
  <sub><b>Прозрачный оверлей (Alt+I):</b> настройка зон захвата прямо поверх окна игры</sub>
</div>

---

## Ключевые возможности

### 1. Три адаптивных режима под любой жанр
- **AR-Проекция** — полупрозрачные glassmorphism-плашки рядом с оригинальным текстом (идеально для Minecraft, RPG, инди, меню).
- **VN Панель диалогов (Dock)** — аккуратная лента субтитров внизу экрана с отдельным бейджем имени персонажа и защитой от посимвольной печати (debounce).
- **Снайпер / Линза (`Alt+L`)** — экран полностью чист, перевод всплывает ровно под курсором на пару секунд (тултипы, инвентарь, описания предметов в модах).

### 2. Умный каскад переводчиков + авто-резерв
Работает сразу после установки без регистрации и ключей:
- **Умный Авто-каскад (по умолчанию):** `Google Free → Bing / Edge → Яндекс → Lingva → MyMemory`. Если один сервис временно недоступен — мгновенный переход на следующий.
- **Контекстные нейросети и API:** `Gemini Flash`, `OpenAI-совместимый (OpenRouter / DeepSeek / LM Studio)`, `DeepL API`, `Ollama` (100% локально без интернета), `LibreTranslate`.
- **Умная локализация диалогов:** сохраняет контекст последних реплик, глоссарий игровых терминов (`Creeper → Крипер`) и автоматически подстраховывает перевод без обрывов и заглушек.
- **SQLite-кэш:** повторяющиеся фразы и интерфейс переводятся за **0 мс**.

### 3. Встроенный Центр обновлений (OTA + SHA-256)
- Проверяет релизы на GitHub Releases или на вашем сервере (`latest.json`).
- Скачивает установщик исключительно по **HTTPS**, проверяет **SHA-256** контрольную сумму и запускает обновление в один клик.

---

## Горячие клавиши

| Комбинация | Действие |
| :--- | :--- |
| `Alt + T` | Старт / Пауза захвата и перевода |
| `Alt + L` | Мгновенный перевод области вокруг курсора (**Линза**) |
| `Alt + I` | Разблокировать / заблокировать оверлей для перетаскивания рамок поверх игры |
| `Ctrl + Shift + T` | Показать / скрыть панель управления |

---

## Установка

### Для пользователей (в 1 клик)
1. Нажми на кнопку ниже — сразу начнётся скачивание установщика для Windows:

   [![Скачать Veyra-Setup.exe](https://img.shields.io/badge/⬇%20%20Скачать%20Veyra--Setup.exe-10b981?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/vampire96426-hash/veyra-/releases/latest/download/Veyra-Setup.exe)

2. Запусти `Veyra-Setup.exe` (поддерживается русский и английский язык).
3. Открой игру в режиме **«В окне»** или **«Окно без рамки» (Borderless)** и нажми **`Alt + T`**.

### Сборка из исходников (для разработчиков)
Требуются: **Rust (MSVC)**, **Node.js 20+**, **pnpm**, **WebView2 Runtime**.

```powershell
# 1. Установить зависимости фронтенда
pnpm install

# 2. Запустить в режиме разработки
pnpm tauri dev

# 3. Собрать готовый Windows-установщик (.exe NSIS)
pnpm tauri build
```

---

## Подключение автообновлений к своему репозиторию GitHub

1. Запушьте проект в ваш GitHub-репозиторий (например, `https://github.com/<USERNAME>/veyra`).
2. Укажите URL `https://api.github.com/repos/<USERNAME>/veyra/releases/latest` в `src-tauri/src/models.rs` (или прямо в приложении во вкладке **Обновления**).
3. Создайте и отправьте тег релиза:
   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```
4. Встроенный workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) сам соберёт NSIS-установщик `.exe`, посчитает `SHA256SUMS.txt` и опубликует релиз — пользователи сразу увидят обновление внутри программы!

---

## Лицензия

Распространяется под лицензией **MIT**. Подробнее в файле [LICENSE](LICENSE).
