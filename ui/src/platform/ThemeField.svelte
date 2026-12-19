<script lang="ts">
  import type { GlobalSettingsType } from "../lib/bindings/GlobalSettingsType";
  import { Theme } from "../lib/bindings/Theme";
  import { t } from "../lib/i18n/i18n.svelte";
  import FormField from "../components/ui/FormField.svelte";
  import Select from "../components/ui/Select.svelte";
  import { MenuAlign } from "../components/ui/menu.constants";

  type ThemeFieldPropsType = { draft: GlobalSettingsType };

  let { draft = $bindable() }: ThemeFieldPropsType = $props();

  const themes = $derived([
    { value: Theme.DARK, label: t.theme_dark() },
    { value: Theme.LIGHT, label: t.theme_light() },
  ]);
</script>

<FormField id="set-theme" label={t.settings_theme()}>
  <Select
    id="set-theme"
    value={draft.theme}
    options={themes}
    label={t.settings_theme()}
    align={MenuAlign.LEFT}
    onchange={(theme) => (draft.theme = theme)}
  />
</FormField>
