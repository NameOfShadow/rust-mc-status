# Инструкции для отправки изменений

## ✅ Что уже сделано:

1. ✅ Обновлен `.gitignore` (добавлены временные файлы)
2. ✅ Добавлен GitLab remote
3. ✅ Создан коммит версии 2.0.0
4. ✅ Создан тег v2.0.0

## 📤 Отправка на GitHub:

```bash
# Отправить коммиты
git push origin main

# Отправить тег
git push origin v2.0.0
```

Если требуется аутентификация, используйте один из способов:

### Вариант 1: Personal Access Token (рекомендуется)
```bash
# GitHub требует Personal Access Token вместо пароля
# Создайте токен на: https://github.com/settings/tokens
# Затем используйте токен как пароль при push
```

### Вариант 2: SSH ключ
```bash
# Изменить remote на SSH
git remote set-url origin git@github.com:NameOfShadow/rust-mc-status.git
git push origin main
git push origin v2.0.0
```

## 📤 Отправка на GitLab:

```bash
# Отправить коммиты
git push gitlab main

# Отправить тег
git push gitlab v2.0.0
```

Если требуется аутентификация:
```bash
# Используйте Personal Access Token или SSH
# GitLab токены: https://gitlab.com/-/profile/personal_access_tokens
```

## 🔄 Создание Pull Request (если нужно):

Если вы хотите создать Pull Request из ветки:

```bash
# Создать новую ветку
git checkout -b release/v2.0.0

# Отправить ветку
git push origin release/v2.0.0

# Затем на GitHub/GitLab создать Pull Request через веб-интерфейс
```

## 📋 Текущий статус:

- Коммит создан: `7bd78bd`
- Тег создан: `v2.0.0`
- Файлы готовы к отправке
- Remotes настроены:
  - origin: https://github.com/NameOfShadow/rust-mc-status.git
  - gitlab: https://gitlab.com/nameofshadow/rust-mc-status.git

## 🎯 Следующие шаги:

1. Настроить аутентификацию (Personal Access Token или SSH)
2. Выполнить `git push origin main && git push origin v2.0.0`
3. Выполнить `git push gitlab main && git push gitlab v2.0.0`
4. (Опционально) Создать Release на GitHub/GitLab через веб-интерфейс

