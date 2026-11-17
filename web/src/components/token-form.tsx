import { useState, type FormEvent } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { LoginShell } from "@/components/login-shell";

type Props = { message: string; onDone: (token: string) => void };

export function TokenForm({ message, onDone }: Props) {
  const [token, setToken] = useState("");

  function submit(event: FormEvent) {
    event.preventDefault();
    onDone(token.trim());
  }

  return (
    <LoginShell title="FORTA Machine Ontology" subtitle="Paste the access token to connect">
      <form onSubmit={submit} className="space-y-4">
        <label className="block text-xs font-medium text-ink/80">
          <span className="mb-1.5 block">Access token</span>
          <Input type="password" value={token} onChange={(event) => setToken(event.target.value)} autoComplete="current-password" autoFocus required />
        </label>
        {message && (
          <p role="alert" className="rounded-lg border border-bad/30 bg-bad/10 px-3 py-2 text-sm text-bad">
            {message}
          </p>
        )}
        <Button type="submit" variant="primary" className="w-full">
          Connect
        </Button>
      </form>
    </LoginShell>
  );
}
