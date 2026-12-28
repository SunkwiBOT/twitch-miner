import { chosenAvatar } from "../accounts/chosen-avatar";
import { demoRestartStrategy, demoResumeBetting } from "./demo-betting";
import { demoChangeChannel } from "./demo-channel-breaks";
import { followPinnedOnly } from "../accounts/farm.utils";
import { PLATFORM_FARM_ROWS } from "../../platform/farm";
import { readDemoFollows, savedDemoFollows } from "./demo-follow-sync";
import { DEMO_SUPPORT_CHANNEL } from "./demo-fixtures";
import { AccountStatus } from "../bindings/AccountStatus";
import type { CommandType } from "../bindings/CommandType";
import { LoginFlowStatus } from "../bindings/LoginFlowStatus";
import { newAccount } from "./demo-accounts";
import { push } from "./demo-snapshot";
import { demo, iso, now } from "./demo-state";

export const settleLogin = (accountId: string): void => {
  if (!demo.login) {
    return;
  }

  demo.login = { ...demo.login, status: LoginFlowStatus.COMPLETED, account_id: accountId };
  push();

  setTimeout(() => {
    demo.login = null;
    push();
  }, 2_000);
};

export const addMiningAccount = (): string => {
  const account = newAccount(AccountStatus.MINING);

  demo.accounts = [...demo.accounts, account];

  return account.id;
};

export const randomCode = (): string =>
  Array.from(
    { length: 8 },
    () => "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"[Math.floor(Math.random() * 32)],
  ).join("");

export const handleCommand = (command: CommandType): void => {
  switch (command.command) {
    case "CANCEL_LOGIN": {
      clearTimeout(demo.loginTimer);
      demo.loginTimer = undefined;
      demo.login = null;
      break;
    }

    case "CANCEL_IMPORT_TOKENS":
    case "DISMISS_IMPORT_TOKENS": {
      demo.pendingImport = null;
      break;
    }

    case "REMOVE_ACCOUNT": {
      demo.accounts = demo.accounts.filter((a) => a.id !== command.account_id);
      break;
    }

    case "SET_ACCOUNT_SETTINGS": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        const before = account.settings;

        // ! As the core does: a save keeps what only its own commands change.
        account.settings = {
          ...command.settings,
          paused_until: account.settings.paused_until,
          dismissed_notices: account.settings.dismissed_notices,
        };
        account.rowsSetAside = followPinnedOnly(
          before.farm,
          account.settings.farm,
          account.rowsSetAside ?? [],
          PLATFORM_FARM_ROWS,
        );
        savedDemoFollows(account, before, DEMO_SUPPORT_CHANNEL, push);
        account.mining =
          account.settings.enabled && account.status !== AccountStatus.LOGIN_REQUIRED;
      }

      break;
    }

    case "REORDER_ACCOUNTS": {
      const byId = new Map(demo.accounts.map((a) => [a.id, a]));

      demo.accounts = [
        ...command.account_ids.flatMap((id) => {
          const found = byId.get(id);

          return found ? [found] : [];
        }),
        ...demo.accounts.filter((a) => !command.account_ids.includes(a.id)),
      ];
      break;
    }

    case "SET_GLOBAL_SETTINGS": {
      demo.globalSettings = { ...command.settings, steam: demo.globalSettings.steam };
      break;
    }

    case "SET_STEAM_KEY": {
      demo.globalSettings.steam = {
        ...demo.globalSettings.steam,
        api_key: command.api_key,
        steam_id: command.steam_id,
      };
      break;
    }

    case "READ_STEAM_LINKS": {
      break;
    }

    case "REFRESH_STEAM_LINK": {
      demo.steamLinks = demo.steamLinks.map((link) =>
        link.steam_id === command.steam_id ? { ...link, read_at: iso(now()) } : link,
      );
      break;
    }

    case "UNLINK_STEAM_LINK": {
      demo.steamLinks = demo.steamLinks.filter((link) => link.steam_id !== command.steam_id);
      demo.accounts = demo.accounts.map((account) => ({
        ...account,
        settings: {
          ...account.settings,
          steam_links: account.settings.steam_links.filter((id) => id !== command.steam_id),
        },
      }));
      break;
    }

    case "SYNC_FOLLOWS": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        readDemoFollows(account, DEMO_SUPPORT_CHANNEL, push);
      }

      break;
    }

    case "REFRESH_ACCOUNT": {
      break;
    }

    case "REFRESH_INVENTORY": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.inventoryReadAt = now();
      }

      break;
    }

    case "CLAIM_DROP": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (!account) {
        break;
      }

      // ! The command names Twitch's instance, the progress is kept by drop.
      const state = [...account.progress.values()].find(
        (entry) => entry.instanceId === command.drop_instance_id,
      );

      if (state && !state.claimed) {
        state.claimed = true;
        state.claimedAt = now();
        account.stats.drops_claimed += 1;
      }

      break;
    }

    case "SET_PASSPHRASE": {
      break;
    }

    case "UNLOCK": {
      demo.vaultUnlocked = true;
      break;
    }

    case "LOCK": {
      demo.vaultUnlocked = false;
      break;
    }

    case "ADD_SPAM_CHANNEL": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account && !account.spam_channels.some((c) => c.login === command.login)) {
        account.spam_channels = [
          ...account.spam_channels,
          { login: command.login, in_points: true },
        ];
      }

      break;
    }

    case "FORGET_SPAM_CHANNEL": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.spam_channels = account.spam_channels.filter((c) => c.login !== command.login);
      }

      break;
    }

    case "CANCEL_BURST": {
      break;
    }

    case "DISMISS_STAR_PROMPT": {
      demo.starPrompt = false;
      break;
    }

    case "CHANGE_CHANNEL":
      demoChangeChannel(command.account_id, command.channel_id);
      break;

    case "RESUME_BETTING":
      demoResumeBetting(command.account_id, command.login);
      break;

    case "RESTART_VIRTUAL_STRATEGY":
      demoRestartStrategy(command.strategy_id);
      break;

    case "DISMISS_NOTICE": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account && !account.settings.dismissed_notices?.includes(command.notice)) {
        account.settings = {
          ...account.settings,
          dismissed_notices: [...(account.settings.dismissed_notices ?? []), command.notice],
        };
      }

      break;
    }

    case "SET_ACCOUNT_NICKNAME": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.nickname = command.nickname?.trim() || undefined;
      }

      break;
    }

    case "SET_ACCOUNT_AVATAR": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.chosen_avatar = command.seed ? chosenAvatar(command.seed) : undefined;
      }

      break;
    }

    case "PAUSE_ACCOUNT": {
      const account = demo.accounts.find((a) => a.id === command.account_id);

      if (account) {
        account.settings = { ...account.settings, paused_until: command.until };
      }

      break;
    }

    case "PAUSE_ALL_ACCOUNTS": {
      demo.accounts = demo.accounts.map((account) => ({
        ...account,
        settings: { ...account.settings, paused_until: command.until },
      }));
      break;
    }

    case "CANCEL_ACCOUNT_SIGN_IN":
    case "SIGN_OUT_ACCOUNT": {
      demo.site_account = {
        connection: { type: "SIGNED_OUT" },
        sync_minutes: demo.site_account.sync_minutes,
        miner_name: demo.site_account.miner_name,
      };
      break;
    }

    case "SET_MINER_NAME": {
      demo.site_account = {
        ...demo.site_account,
        miner_name: {
          ...demo.site_account.miner_name,
          name: command.name?.trim() || undefined,
        },
      };
      break;
    }
  }

  push();
};
