#!/usr/bin/env bash
# install agent skills
set -e
cd "$(dirname "$0")/.."

# engineering skills
npx skills@latest add mattpocock/skills

# visual taste skill
npx skills add https://github.com/Leonxlnx/taste-skill --skill "design-taste-frontend"

# design review skill
npx impeccable install

# ui ux skill
npm install -g ui-ux-pro-max-cli
uipro init --ai claude

# reverse engineering mcp
# npx rea-agents setup
echo "done"
