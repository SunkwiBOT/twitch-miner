<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { LATEST_RELEASE_URL, REPO_URL } from "../../lib/partners.constants";
  import Icon from "../ui/Icon.svelte";
</script>

<!-- Fixed height; `App.svelte` is not touched, `main.ts` reserves the space (`.demo-mode #app`). -->
<div
  class="fixed inset-x-0 top-0 z-50 flex h-9 items-center justify-center gap-4 bg-primary px-3 text-xs font-medium text-primary-foreground"
>
  <span>{t.demo_banner_text()}</span>
  <a
    class="inline-flex items-center gap-1 underline underline-offset-2"
    href={REPO_URL}
    rel="noopener"
    target="_blank"
  >
    <Icon name={IconName.GITHUB} size={14} />
    GitHub
  </a>
  <a
    class="inline-flex items-center gap-1 underline underline-offset-2"
    href={LATEST_RELEASE_URL}
    rel="noopener"
    target="_blank"
  >
    <Icon name={IconName.IMPORT} size={14} />
    {t.demo_banner_download()}
  </a>
</div>
