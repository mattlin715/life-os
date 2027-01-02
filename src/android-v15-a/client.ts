import type { LocalChange, LocalState } from "../android-v15-full/local";
import { invoke as tauriInvoke } from "@tauri-apps/api/core";

export type SourceChoice =
  | { action: "add"; source: string; revision: string; role: "start" | "later" }
  | { action: "keep"; ordinal: number };
export type Request =
  | { kind: "local"; change: LocalChange }
  | { kind: "moment_create"; content: string; name?: string | null }
  | {
      kind: "moment_correct";
      id: string;
      expected: string;
      content: string;
      name?: string | null;
    }
  | { kind: "moment_delete"; id: string; expected: string }
  | {
      kind: "u_create";
      title: string | null;
      body: string;
      sources: SourceChoice[];
    }
  | {
      kind: "u_revise";
      id: string;
      expected: string;
      title: string | null;
      body: string;
      sources: SourceChoice[];
    }
  | { kind: "u_delete"; id: string; expected: string }
  | {
      kind: "moment_create_linked";
      content: string;
      name?: string | null;
      understanding: string;
      expected: string;
    };
export type Ref = {
  ordinal: number;
  role: "start" | "later";
  state: "bound" | "removed";
  source: string | null;
  revision: string | null;
};
export type Understanding = {
  references?: (
    | { state: "removed" }
    | {
        state: "bound";
        revision: string;
        answer_revision?: string | null;
        model: string;
        provider: string;
        purpose: string;
        at: number;
        reference: {
          text: string;
          interpretation?: string;
          uncertainty: string;
          citations: { field: string; quote: string }[];
        };
      }
  )[];
  author?: "user" | "adopted_ai" | "assisted";
  id: string;
  revision: string;
  seq: number;
  created_at?: string;
  saved_at?: string;
  predecessor?: string | null;
  title: string | null;
  body: string;
  refs: Ref[];
};
export type Moment = {
  id: string;
  revision: string;
  content: string;
  name?: string | null;
  created_at: string;
  updated_at: string;
  current_revision?: string;
  links?: { understanding: string; revision: string }[];
};
export type Receipt = {
  op_id: string;
  state:
    | "in_progress"
    | "unknown"
    | "not_applied"
    | "committed_current"
    | "committed_superseded"
    | "committed_not_current"
    | "committed_result_removed"
    | "committed_deleted"
    | "not_found";
  result_id: string | null;
  revision: string | null;
};
export type Operation = {
  view: Receipt;
  kind:
    | Request["kind"]
    | Exclude<LocalChange["kind"], "review_answer">
    | "record_correct"
    | "record_skip" | "record_reject" | "revision_purge"
    | "record_delete"
    | "ai_consume"
    | "ai_settle"
    | "ai_cleanup"
    | "record_save"
    | "p4_consume"
    | "p4_settle"
    | "p4_accept"
    | "p4_revise"
    | "p4_remove"
    | "p4_purge"
    | "p4_cleanup";
  prepared_at: string;
  settled_at: string | null;
};
export type Impact = {
  revisions: number;
  source_references: number;
  followups: number;
  receipts: number;
  artifacts: number;
  historical_dependencies: number;
};
export type Edit = { handle: string; impact: Impact | null };
export interface AClient {
  local?(): Promise<LocalState>;
  ready(): Promise<{ state: "ready"; synthetic_only: true }>;
  moments(
    cursor?: string | null,
  ): Promise<{ items: Moment[]; cursor: string | null }>;
  moment(id: string, revision?: string | null): Promise<Moment>;
  understandings(
    cursor?: string | null,
  ): Promise<{ ids: string[]; cursor: string | null }>;
  understanding(id: string, revision?: string | null): Promise<Understanding>;
  byMoment(id: string): Promise<string[]>;
  begin(request: Request): Promise<Edit>;
  abandon(handle: string): Promise<void>;
  submit(handle: string, request: Request): Promise<Receipt>;
  status(op: string): Promise<Receipt>;
  operations(): Promise<Operation[]>;
  resolve(op: string): Promise<Receipt>;
  acknowledge(op: string): Promise<{ closure: "closed" }>;
}
const full = import.meta.env.VITE_LIFE_OS_FULL === "1";
function invoke<T>(
  command: string,
  args: Record<string, unknown> = {},
): Promise<T> {
  if (!full) return tauriInvoke(command, args);
  let payload = args;
  const r = args.request as Request | undefined;
  if (r && "content" in r) {
    const { name, ...moment } = r;
    payload = {
      ...args,
      request: { kind: "named", title: name ?? null, moment },
    };
  }
  return tauriInvoke("v15_core", {
    request: { op: command.slice("v15_a_".length), ...payload },
  });
}
export const client: AClient = {
  ...(full ? { local: () => invoke<LocalState>("v15_a_local") } : {}),
  ready: () => invoke("v15_a_storage_status"),
  moments: (cursor = null) =>
    invoke("v15_a_moment_list", { limit: 10, cursor }),
  moment: (id, revision = null) => invoke("v15_a_moment_get", { id, revision }),
  understandings: (cursor = null) =>
    invoke("v15_a_understanding_list", { limit: 10, cursor }),
  understanding: (id, revision = null) =>
    invoke("v15_a_understanding_get", { id, revision }),
  byMoment: (id) => invoke("v15_a_understanding_by_moment", { id }),
  begin: (request) => invoke("v15_a_begin_edit", { request }),
  abandon: (handle) => invoke("v15_a_abandon_edit", { handle }),
  submit: (handle, request) => invoke("v15_a_submit", { handle, request }),
  status: (opId) => invoke("v15_a_operation_status", { opId }),
  operations: () => invoke("v15_a_operation_list"),
  resolve: (opId) => invoke("v15_a_resolve_pending", { opId, confirmed: true }),
  acknowledge: (opId) =>
    invoke("v15_a_acknowledge_operation", { opId, confirmed: true }),
};
