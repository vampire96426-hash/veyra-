<div align="center">

<img src="assets/banner.jpg" alt="Veyra — Universal Game Overlay Translator" width="100%" />

<br />

<img src="assets/logo.png" alt="Veyra Logo" width="84" />

# VEYRA

**Универсальный игровой оверлей-переводчик нового поколения**  
*Переводит игры в реальном времени поверх экрана — без консоли, без вмешательства в файлы игры и без обязательных API-ключей.*

<br />

[![Скачать Veyra для Windows (.exe)](https://img.shields.io/badge/⬇%20%20СКАЧАТЬ%20VEYRA%20ДЛЯ%20WINDOWS%20(.EXE)-10b981?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/vampire96426-hash/veyra-/releases/latest/download/Veyra-Setup.exe)
[![Все релизы](https://img.shields.io/badge/Страница%20релизов%20и%20SHA--256-6366f1?style=for-the-badge)](https://github.com/vampire96426-hash/veyra-/releases/latest)

<br />

[![Version](https://img.shields.io/badge/version-0.2.1-6366f1?style=flat-square)](CHANGELOG.md)
[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0ea5e9?style=flat-square&logo=windows)](#установка)
[![License](https://img.shields.io/badge/License-MIT-f59e0b?style=flat-square)](LICENSE)

</div>

---

## Почему Veyra?

| Возможность | Veyra | Типичные аналоги |
| :--- | :---: | :---: |
| **Полноценный установщик Windows (`.exe`)** | ✅ | ❌ Часто скрипты в консоли |
| **Безопасно для античитов (внешний оверлей)** | ✅ | ⚠️ Иногда хуки памяти |
| **Работает сразу без платных ключей** | ✅ Умный авто-режим | ❌ Нужен ключ DeepL/OpenAI |
| **Click-Through (клики проходят сквозь текст)** | ✅ | ⚠️ Перекрывает управление |
| **Замена иностранного текста прямо на месте (AR)** | ✅ | ⚠️ Громоздкие окна |
| **Автоопределение игры по `.exe` и профили** | ✅ | ❌ Ручная настройка |
| **Встроенное автообновление с проверкой SHA-256** | ✅ | ❌ Ручная переустановка |

---

## Скриншоты

<div align="center">
  <img src="assets/dashboard-preview.png" alt="Панель управления Veyra" width="92%" />
  <br />
  <sub><b>Панель управления:</b> быстрый старт, выбор процесса, редактор зон и настройка стиля</sub>
  <br /><br />
  <img src="assets/overlay-preview.png" alt="Интерактивный оверлей Veyra" width="92%" />
  <br />
  <sub><b>Прозрачный оверлей (Alt+I):</b> настройка зон захвата прямо поверх окна игры</sub>
</div>

---

## Три режима под любой жанр

- **AR-Проекция (In-Place)** — аккуратные плашки появляются прямо на месте иностранного текста, заменяя его переводом без перекрытия остального экрана (Minecraft, RPG, инди, квесты).
- **VN Панель диалогов (Dock)** — плавная лента субтитров внизу экрана с именем персонажа и защитой от посимвольной печати (визуальные новеллы, JRPG).
- **Снайпер / Линза (`Alt+L`)** — экран остаётся чистым, перевод всплывает рядом с курсором только при нажатии горячей клавиши (инвентарь, скиллы, описания предметов).

---

## Горячие клавиши

| Комбинация | Действие |
| :--- | :--- |
| `Alt + T` | Старт / Пауза перевода |
| `Alt + L` | Мгновенный перевод под курсором (**Линза**) |
| `Alt + I` | Настроить рамки захвата поверх игры |
| `Ctrl + Shift + T` | Показать / скрыть панель управления |

---

## Установка

### Для пользователей (в 1 клик)
1. Нажми на кнопку ниже — сразу начнётся скачивание установщика для Windows:

   [![Скачать Veyra-Setup.exe](https://img.shields.io/badge/⬇%20%20Скачать%20Veyra--Setup.exe-10b981?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/vampire96426-hash/veyra-/releases/latest/download/Veyra-Setup.exe)

2. Запусти `Veyra-Setup.exe` (русский / английский язык).
3. Запусти игру в режиме **«В окне»** или **«Окно без рамки» (Borderless)** и нажми **`Alt + T`**.

### Сборка из исходников
Требуются: **Rust (MSVC)**, **Node.js 20+**, **pnpm**, **WebView2 Runtime**.

```powershell
pnpm install
pnpm tauri dev
pnpm tauri build
```

---

## Лицензия

Распространяется под лицензией **MIT**. Подробнее в файле [LICENSE](LICENSE).
