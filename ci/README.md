# CI / Release

Файлы `build.yml` и `release.yml` — готовые workflow для GitHub Actions (сборка на windows-latest и автоматический релиз с NSIS-установщиком через tauri-action).

GitHub отклоняет публикацию workflow-файлов токеном без scope `workflow`, поэтому они лежат здесь. Чтобы включить:

1. Добавьте токену scope `workflow` (Settings → Developer settings → Personal access tokens) или используйте другой токен.
2. Скопируйте файлы: `mkdir -p .github/workflows && cp ci/*.yml .github/workflows/`
3. Закоммитьте и запушьте.
4. Для релиза: `git tag v0.1.1 && git push origin v0.1.1`.
