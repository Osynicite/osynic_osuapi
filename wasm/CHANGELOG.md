# CHANGELOG

## Unreleased

- Corrected query/form encoding for the WASM transport: OAuth form bodies are now
  URL-encoded, refresh without a stored refresh token returns an error, beatmapsets
  search uses the API parameter names, beatmap attributes are sent as a JSON body,
  rulesets use lowercase ruleset names and id lists are repeated `ids[]` parameters.
- Wrapper methods and generated TypeScript types are unchanged in name; see the root
  `CHANGELOG.md` for the full list of fixes and compatibility notes.

## 0.1.9

- Fixed Rank struct to have an optional country field.
- Added UserAccountHistory struct and included it in the User struct as an optional field.
- Added Banner struct and included it in the User struct as optional fields.
- Added Badge struct and included it in the User struct as an optional field.

## 0.1.8

- Fixed Group struct to have an optional colour field.

## 0.1.7

- Fixed Team struct to have an optional flag_url field.
