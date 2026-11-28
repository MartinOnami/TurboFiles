import { useEffect, useState } from "react";
import { Lock, X } from "lucide-react";
import type { DirEntry } from "@/lib/types";
import { permsToOctal } from "@/lib/utils";

export type ChmodScope = "all" | "files" | "dirs";

export interface ChmodResult {
  mode: number;
  /** Set when a folder's contents should change too. */
  recursive?: ChmodScope;
}

const WHO = ["Owner", "Group", "Public"];
const BITS: [string, number][] = [
  ["Read", 4],
  ["Write", 2],
  ["Execute", 1],
];

/**
 * FileZilla-style "File permissions" dialog: a read/write/execute grid kept in
 * sync with a numeric value, plus "recurse into subdirectories" for folders.
 */
// ponytail: plain 3-digit modes only; add setuid/sticky if anyone needs them.
export function PermissionsDialog({
  entry,
  onResolve,
}: {
  entry: DirEntry | null;
  onResolve: (result: ChmodResult | null) => void;
}) {
  const [octal, setOctal] = useState("644");
  const [recurse, setRecurse] = useState(false);
  const [scope, setScope] = useState<ChmodScope>("all");

  useEffect(() => {
    if (!entry) return;
    setOctal(permsToOctal(entry.permissions) ?? (entry.kind === "directory" ? "755" : "644"));
    setRecurse(false);
    setScope("all");
  }, [entry]);

  if (!entry) return null;
  const valid = /^[0-7]{3}$/.test(octal);
  const digits = valid ? octal.split("").map(Number) : [0, 0, 0];
  const toggle = (who: number, bit: number) => {
    const next = [...digits];
    next[who] ^= bit;
    setOctal(next.join(""));
  };
  const isDir = entry.kind === "directory";
  const submit = () => {
    if (!valid) return;
    onResolve({ mode: parseInt(octal, 8), recursive: isDir && recurse ? scope : undefined });
  };

  return (
    <div
      className="fixed inset-0 z-[100] flex items-center justify-center bg-black/40 p-4"
      onMouseDown={() => onResolve(null)}
    >
      <div
        className="w-full max-w-sm rounded-lg border border-border bg-surface shadow-xl"
        onMouseDown={(e) => e.stopPropagation()}
      >
        <header className="flex items-center justify-between border-b border-border px-4 py-3">
          <h2 className="flex items-center gap-2 text-sm font-semibold text-fg">
            <Lock size={15} className="text-accent" /> File permissions
          </h2>
          <button
            onClick={() => onResolve(null)}
            className="rounded p-1 text-subtle hover:bg-muted hover:text-fg"
            aria-label="Cancel"
          >
            <X size={15} />
          </button>
        </header>

        <div className="flex flex-col gap-3 px-4 py-3 text-xs">
          <p className="truncate text-fg" title={entry.path}>
            {entry.path}
          </p>
          <table className="w-full">
            <thead>
              <tr className="text-subtle">
                <th />
                {BITS.map(([label]) => (
                  <th key={label} className="pb-1 font-normal">
                    {label}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {WHO.map((who, i) => (
                <tr key={who}>
                  <td className="py-1 text-fg">{who}</td>
                  {BITS.map(([label, bit]) => (
                    <td key={label} className="text-center">
                      <input
                        type="checkbox"
                        aria-label={`${who} ${label}`}
                        checked={(digits[i] & bit) !== 0}
                        onChange={() => toggle(i, bit)}
                      />
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
          <label className="flex items-center gap-2 text-subtle">
            Numeric value
            <input
              value={octal}
              onChange={(e) => setOctal(e.target.value.trim())}
              onKeyDown={(e) => {
                if (e.key === "Enter") submit();
              }}
              maxLength={3}
              autoFocus
              className={`h-7 w-16 rounded border bg-bg px-2 font-mono text-sm text-fg focus:outline-none focus:ring-1 focus:ring-accent ${valid ? "border-border" : "border-danger"}`}
            />
          </label>
          {isDir && (
            <div className="flex flex-col gap-1.5 rounded-md border border-border p-2">
              <label className="flex items-center gap-2 text-fg">
                <input
                  type="checkbox"
                  checked={recurse}
                  onChange={(e) => setRecurse(e.target.checked)}
                />
                Recurse into subdirectories
              </label>
              {recurse &&
                (
                  [
                    ["all", "Apply to all files and folders"],
                    ["files", "Apply to files only"],
                    ["dirs", "Apply to folders only"],
                  ] as [ChmodScope, string][]
                ).map(([value, label]) => (
                  <label key={value} className="ml-5 flex items-center gap-2 text-subtle">
                    <input
                      type="radio"
                      name="chmod-scope"
                      checked={scope === value}
                      onChange={() => setScope(value)}
                    />
                    {label}
                  </label>
                ))}
            </div>
          )}
        </div>

        <footer className="flex justify-end gap-2 border-t border-border px-4 py-3">
          <button
            onClick={() => onResolve(null)}
            className="rounded-md border border-border px-4 py-1.5 text-xs text-subtle hover:bg-muted hover:text-fg"
          >
            Cancel
          </button>
          <button
            onClick={submit}
            disabled={!valid}
            className="rounded-md bg-accent px-4 py-1.5 text-xs font-medium text-accent-fg hover:opacity-90 disabled:opacity-40"
          >
            Apply
          </button>
        </footer>
      </div>
    </div>
  );
}
