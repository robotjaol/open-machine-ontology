#!/usr/bin/env bash
# add ui references
set -e
cd "$(dirname "$0")/../web"

# base shadcn parts
npx shadcn@latest add button input table tabs dialog sheet command badge -y

# animated parts
npx shadcn@latest add @magicui/number-ticker -y
npx shadcn@latest add @aceternity/bento-grid -y

# map parts
if [ "$WITH_MAP" = "1" ]; then
  npx shadcn@latest add @mapcn/map -y
fi

# 21st.dev mcp
# npx @21st-dev/cli@latest init --client claude
echo "done"
