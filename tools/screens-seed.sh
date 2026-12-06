#!/usr/bin/env bash
# Test notes for the screen check (screens.yml passes this as "seed"): a few notes in a couple of folders, with
# #tags and checkboxes, so the lists, Folders, Tags and a note are drawn with something in them. Runs after the app's
# first open, with adb on hand and PLENTY_PKG set (a debug build: run-as works).
set -eu
pkg="${PLENTY_PKG:?}"

put() {
  # $1: the note's place in the notes folder, $2: what it says
  local dir
  dir=$(dirname "$1")
  printf '%s\n' "$2" | adb shell "run-as $pkg sh -c 'mkdir -p files/Notes/$dir && cat > \"files/Notes/$1\"'"
}

put "Shopping.md" "- [x] Bread
- [ ] Milk
- [ ] Apples
- [ ] Coffee

#shopping"
put "Ideas.md" "## Weekend

Fix the gate, plant the herbs, and take the dog to the beach. #home #weekend"
put "Recipes/Pasta.md" "# Tomato pasta

1. Boil the water
2. Fry the garlic in olive oil
3. Add tomatoes and basil

Serves 4. #recipes"
put "Recipes/Pancakes.md" "1 cup flour, 1 egg, 1 cup milk. Rest 10 minutes. #recipes"
put "Work/Meeting notes.md" "## Agenda

- Budget
- Roster for December

| Who | What |
| --- | --- |
| Sam | Rota |
| Alex | Budget |"
echo "Added 5 notes"
