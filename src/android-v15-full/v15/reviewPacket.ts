type Pin = { id: string; revision: string; text?: string };
type Range = {
  from: string;
  through: string;
  offset_minutes: number;
  relevant: boolean;
};
type Source = {
  alias: string;
  pin: Pin;
  body: string;
  at: string;
  parent?: string;
};
type Packet = {
  protocol?: number;
  round?: number;
  notes?: string[];
  token: string;
  provider: string;
  model: string;
  purpose: string;
  offline: boolean;
  sources: Source[];
  body: string;
};

// This is a display consistency check. Only the native owner determines
// eligibility and sends the original bytes. Never reconstruct a request here.
export function matchesDisclosure(
  p: Packet,
  pins: Pin[],
  purpose: string,
  range?: Range,
  dialogue?: {round:number;notes:string[]},
): boolean {
  try {
    if (
      !p.token ||
      p.provider !== "Gemini" ||
      p.model !== "gemini-3.1-flash-lite" ||
      typeof p.offline !== "boolean" ||
      p.purpose !== purpose ||
      !pins.length ||
      !Array.isArray(p.sources) ||
      p.sources.length !== pins.length
    )
      return false;
    const envelope = JSON.parse(p.body);
    const { contents } = envelope;
    if (
      !Array.isArray(contents) ||
      contents.length !== 1 ||
      Object.keys(envelope).some(
        (k) => !["contents", "generationConfig"].includes(k),
      ) ||
      Object.keys(contents[0]).length !== 2 ||
      Object.keys(contents[0].parts[0]).length !== 1 ||
      contents[0].role !== "user" ||
      contents[0].parts.length !== 1
    )
      return false;
    const text = contents[0].parts[0].text;
    // v1 ends the prompt with one line of JSON. Newlines in user text are escaped.
    if (typeof text !== "string" || text.indexOf("\n") < 1) return false;
    const payload = JSON.parse(text.slice(text.lastIndexOf("\n") + 1));
    if (dialogue) {
      const turn=payload.dialogue;
      if (!turn || range || Object.keys(turn).length!==4 ||
          turn.role!=="clarification" || turn.author!=="user" ||
          !Number.isInteger(dialogue.round) || dialogue.round<1 ||
          p.protocol!==5 || turn.round!==dialogue.round || p.round!==dialogue.round ||
          JSON.stringify(turn.notes)!==JSON.stringify(dialogue.notes) ||
          JSON.stringify(p.notes)!==JSON.stringify(dialogue.notes)) return false;
    } else if (payload.dialogue!==undefined || p.round!==undefined || p.notes!==undefined) return false;
    if (
      payload.purpose !== purpose ||
      Object.keys(payload).some(
        (k) => !["purpose", "sources", "range", "dialogue"].includes(k),
      ) ||
      !Array.isArray(payload.sources) ||
      payload.sources.length !== pins.length ||
      new Set(p.sources.map((s) => s.alias)).size !== pins.length
    )
      return false;
    if (
      range
        ? !payload.range ||
          range.from !== payload.range.from ||
          range.through !== payload.range.through ||
          range.offset_minutes !== payload.range.offset_minutes ||
          range.relevant !== true ||
          payload.range.relevant !== true
        : payload.range !== undefined
    )
      return false;
    return p.sources.every(({ pin, alias, body, at, parent }, i) => {
      const row = payload.sources[i];
      const kind = pin.id.startsWith("cr_")
        ? "answer"
        : pin.id.startsWith("u_")
          ? "view"
          : "moment";
      const origin = p.sources.find((s) => s.pin.revision === parent);
      return (
        !!alias &&
        typeof body === "string" &&
        !!body.trim() &&
        (pins[i].text === undefined || pins[i].text === body) &&
        Object.keys(row).every((k) =>
          ["alias", "text", "recordedAt", "author", "kind", "parent"].includes(
            k,
          ),
        ) &&
        pin.id === pins[i].id &&
        pin.revision === pins[i].revision &&
        row.alias === alias &&
        row.author === "user" &&
        row.text === body &&
        row.recordedAt === at &&
        (!dialogue && purpose === "tension_review"
          ? kind === "moment" && row.kind === undefined
          : row.kind === kind) &&
        (kind === "answer"
          ? !!origin && row.parent === origin.alias
          : !parent && row.parent === undefined)
      );
    });
  } catch {
    return false;
  }
}
