import { useEffect, useRef, useState } from "react";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import "@xterm/xterm/css/xterm.css";
import { Download, Loader2, Sparkles } from "lucide-react";
import { api, asApiError, pickSavePath } from "@/lib/api";
import { buildRequest, cleanCommand, parseResponse, providerById, SHELL_PROMPT } from "@/lib/agent";
import { useSettings } from "@/store/useSettings";
import type { TermTarget } from "@/lib/types";

interface TerminalViewProps {
  /** Where the shell gets its login. Read once on mount (remount to change). */
  target: TermTarget;
  /** Hidden terminals stay mounted so the shell survives tab switches. */
  hidden: boolean;
  /** The remote shell ended (e.g. the user typed `exit`). */
  onExit: () => void;
}

/** An interactive SSH shell rendered with xterm.js. */
export function TerminalView({ target, hidden, onExit }: TerminalViewProps) {
  const targetRef = useRef(target);
  const box = useRef<HTMLDivElement>(null);
  const term = useRef<Terminal | null>(null);
  const fit = useRef<FitAddon | null>(null);
  const termId = useRef<string | null>(null);
  const exitRef = useRef(onExit);
  exitRef.current = onExit;
  const [ask, setAsk] = useState("");
  const [asking, setAsking] = useState(false);
  const [hint, setHint] = useState<string | null>(null);

  useEffect(() => {
    const t = new Terminal({
      cursorBlink: true,
      scrollback: 10000,
      fontSize: 13,
      fontFamily: 'ui-monospace, "SF Mono", Menlo, Consolas, monospace',
      theme: { background: "#0b0d12" },
    });
    const f = new FitAddon();
    t.loadAddon(f);
    t.open(box.current!);
    f.fit();
    t.focus();
    term.current = t;
    fit.current = f;
    t.write("Connecting...\r\n");

    let disposed = false;
    api
      .terminalOpen(targetRef.current, t.cols, t.rows, (msg) => {
        if (msg instanceof ArrayBuffer) t.write(new Uint8Array(msg));
        else exitRef.current();
      })
      .then((tid) => {
        if (disposed) void api.terminalClose(tid);
        else termId.current = tid;
      })
      .catch((e) => t.write(`\r\n${asApiError(e)?.message ?? String(e)}\r\n`));

    const input = t.onData((d) => {
      if (termId.current) void api.terminalWrite(termId.current, d);
    });
    const resize = t.onResize(({ cols, rows }) => {
      if (termId.current) void api.terminalResize(termId.current, cols, rows);
    });
    // FitAddon skips the resize while hidden (no size to measure).
    const ro = new ResizeObserver(() => f.fit());
    ro.observe(box.current!);

    return () => {
      disposed = true;
      ro.disconnect();
      input.dispose();
      resize.dispose();
      if (termId.current) void api.terminalClose(termId.current);
      termId.current = null;
      t.dispose();
    };
  }, []);

  useEffect(() => {
    if (hidden) return;
    fit.current?.fit();
    term.current?.focus();
  }, [hidden]);

  // Plain English -> one command, typed at the prompt for the user to review.
  // Never sends Enter: the user decides whether it runs.
  const suggest = async (e: React.FormEvent) => {
    e.preventDefault();
    const request = ask.trim();
    if (!request || !termId.current || asking) return;
    setAsking(true);
    setHint(null);
    try {
      const { agentProvider, agentModel, agentBaseUrl } = useSettings.getState();
      const info = providerById(agentProvider);
      const msgs = [{ role: "user" as const, text: request }];
      const { url, body } = buildRequest(
        info.kind,
        agentModel,
        agentBaseUrl || info.baseUrl,
        msgs,
        SHELL_PROMPT,
        [],
      );
      const cmd = cleanCommand(
        parseResponse(info.kind, await api.llmProxy(agentProvider, url, body)).text,
      );
      if (!cmd) throw new Error("The model did not return a command.");
      // Ctrl-U clears anything already typed at the prompt first.
      await api.terminalWrite(termId.current, "\u0015" + cmd);
      setAsk("");
      setHint("Review the command, then press Enter to run it.");
      term.current?.focus();
    } catch (err) {
      setHint(`${asApiError(err)?.message ?? String(err)} (check Settings > Assistant)`);
    } finally {
      setAsking(false);
    }
  };

  // Save the session output (scrollback included) to a text file.
  const saveOutput = async () => {
    const buf = term.current?.buffer.active;
    if (!buf) return;
    let text = "";
    for (let i = 0; i < buf.length; i++) {
      const line = buf.getLine(i);
      // Long lines wrap across rows; only start a new line where the shell did.
      if (line) text += (i > 0 && !line.isWrapped ? "\n" : "") + line.translateToString(true);
    }
    const stamp = new Date().toISOString().slice(0, 19).replace(/[:T]/g, "-");
    const path = await pickSavePath(`terminal-${stamp}.txt`);
    if (!path) return;
    try {
      await api.saveTextFile(path, text.trimEnd() + "\n");
      setHint(`Saved output to ${path}`);
    } catch (err) {
      setHint(`Could not save: ${asApiError(err)?.message ?? String(err)}`);
    }
  };

  return (
    <div className={hidden ? "hidden" : "flex min-h-0 flex-1 flex-col bg-[#0b0d12]"}>
      <div className="min-h-0 flex-1 p-2">
        <div ref={box} className="h-full" />
      </div>
      <form
        onSubmit={suggest}
        className="flex items-center gap-2 border-t border-white/10 px-3 py-2"
      >
        {asking ? (
          <Loader2 size={14} className="shrink-0 animate-spin text-accent" />
        ) : (
          <Sparkles size={14} className="shrink-0 text-accent" />
        )}
        <input
          value={ask}
          onChange={(e) => setAsk(e.target.value)}
          disabled={asking}
          placeholder="Ask in plain English, e.g. show the 10 biggest files in /var/www"
          aria-label="Describe a command in plain English"
          className="min-w-0 flex-1 bg-transparent text-sm text-slate-100 outline-none placeholder:text-slate-500"
        />
        {hint && <span className="max-w-[45%] truncate text-xs text-slate-400">{hint}</span>}
        <button
          type="button"
          onClick={() => void saveOutput()}
          title="Save output to a file"
          aria-label="Save output to a file"
          className="shrink-0 rounded p-1 text-slate-400 hover:bg-white/10 hover:text-slate-100"
        >
          <Download size={14} />
        </button>
      </form>
    </div>
  );
}
