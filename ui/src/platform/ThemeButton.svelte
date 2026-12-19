<script lang="ts">
  import { Theme } from "../lib/bindings/Theme";
  import { t } from "../lib/i18n/i18n.svelte";
  import { IconName } from "../lib/icons.constants";
  import { app } from "../lib/state/app.svelte";
  import IconButton from "../components/ui/IconButton.svelte";
  import { ButtonSize, ButtonVariant } from "../components/ui/button.constants";
  import { toggleTheme } from "./theme";
</script>

<IconButton
  icon={app.snapshot?.settings.theme === Theme.LIGHT ? IconName.MOON : IconName.SUN}
  label={t.topbar_theme()}
  busy={false}
  disabled={false}
  variant={ButtonVariant.DEFAULT}
  size={ButtonSize.MD}
  onclick={toggleTheme}
/>
