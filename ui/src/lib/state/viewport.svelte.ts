import { MediaQuery } from "svelte/reactivity";

import { REDUCED_MOTION_QUERY, WIDE_LAYOUT_QUERY } from "./state.constants";

export const wideLayout = new MediaQuery(WIDE_LAYOUT_QUERY);
export const reducedMotion = new MediaQuery(REDUCED_MOTION_QUERY);
