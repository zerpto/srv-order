import { ExtensionScope, SegmentedControl, SwitchField, UiProvider } from "@zerpto/ui";
import type { ExtensionLocale } from "@zerpto/ui/extension";
import { useEffect, useState } from "react";
import { BASE_ROUTE, EXTENSION_KEY } from "../extension";
import Routes from "../Routes";
import { OTHER_ACCESS, permissionKeys } from "../permissions";
import { paths } from "../router";
import { mockApiFetch } from "./mock-api";
import { MockLink, navigate, useLocation } from "./mock-router";

/** Keys of the other extensions, so the order pages show the party's link. */
const OTHER_KEYS = Object.values(OTHER_ACCESS).flatMap(([extension, resource]) =>
  ["read", "manage"].map((kind) => `zerpto.${extension}.${resource}.${kind}`),
);

/** Stands in for the web app: the provider, the extension scope and the props of `./Routes`. */
export function MockHost() {
  const { path, search } = useLocation();
  const [locale, setLocale] = useState<ExtensionLocale>("en");
  const [dark, setDark] = useState(false);

  useEffect(() => {
    if (path === "/") navigate(BASE_ROUTE, { replace: true });
  }, [path]);
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
    document.documentElement.lang = locale;
  }, [dark, locale]);

  return (
    <UiProvider locale={locale} Link={MockLink}>
      <header className="flex flex-wrap items-center gap-4 border-b border-zinc-200 px-(--gutter) py-2 dark:border-white/10">
        <SegmentedControl
          size="sm"
          label="Language"
          value={locale}
          onChange={setLocale}
          options={[
            { value: "en", label: "EN" },
            { value: "id", label: "ID" },
          ]}
        />
        <SwitchField label="Dark" checked={dark} onChange={setDark} />
        {/* The host's menu entries. */}
        <MockLink href={paths.list("purchasing")} className="text-sm underline">
          Purchase orders
        </MockLink>
        <MockLink href={paths.list("sales")} className="text-sm underline">
          Sales orders
        </MockLink>
      </header>
      <main className="px-(--gutter) pb-6">
        {!path.startsWith(BASE_ROUTE) && path !== "/" && (
          // Another extension's page (a new receipt or delivery): only the address is shown.
          <p className="py-4 text-sm">
            The web app would open <code>{path + search}</code>.
          </p>
        )}
        {(path.startsWith(BASE_ROUTE) || path === "/") && (
          <ExtensionScope name={EXTENSION_KEY}>
            <Routes
              path={path}
              search={search}
              locale={locale}
              // Everything the manifest declares, so every screen can be tried.
              permissions={[
                ...permissionKeys,
                ...OTHER_KEYS,
                `zerpto.${EXTENSION_KEY}.credit-limits.override`,
              ]}
              navigate={navigate}
              Link={MockLink}
              apiFetch={mockApiFetch}
            />
          </ExtensionScope>
        )}
      </main>
    </UiProvider>
  );
}
