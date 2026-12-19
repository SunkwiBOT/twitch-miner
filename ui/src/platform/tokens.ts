import type { Component } from "svelte";

import { ClientPersonaType } from "../lib/bindings/ClientPersonaType";
import type { TokenCheckType } from "../lib/bindings/TokenCheckType";
import { t } from "../lib/i18n/i18n.svelte";

// ! A heads-up, never a refusal: Twitch may require its client attestation
// from a non-TV client, or the token may lack a scope the miner uses.
export const hasClientWarning = (check: TokenCheckType): boolean =>
  check.persona !== ClientPersonaType.TV || !check.scopes_ok;

// ! What a checked token's row says under it.
export const tokenCheckNote = (check: TokenCheckType): string | null =>
  hasClientWarning(check) ? t.import_tokens_client_warning() : null;

// ! The paste field needs no introduction: the sign-in code is the first way in.
export const TOKEN_PASTE_INTRO: (() => string) | null = null;

export const PLATFORM_TOKEN_PASTE_HELP: Component[] = [];
