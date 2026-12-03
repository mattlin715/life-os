import { describe, expect, it, vi } from "vitest";
import { AFlow } from "./flow";
import type { AClient, Receipt, Request } from "./client";
const saved: Receipt = { op_id: "op-one", state: "committed_current", result_id: "moment-one", revision: "r-one" };
const request: Request = { kind: "moment_create", content: "synthetic text" };
function fixture() {
  const store = {
    begin: vi.fn(async () => ({ handle: "handle-one", impact: null })),
    submit: vi.fn(async () => saved),
    status: vi.fn(async () => saved),
    acknowledge: vi.fn(async () => ({ closure: "closed" as const })),
    abandon: vi.fn(async () => {}),
  } as unknown as AClient;
  return { store, flow: new AFlow(store) };
}
describe("Android A save and terminal closure are independent", () => {
  it("shares a concurrent same-input save, including different property order", async () => {
    const { store, flow } = fixture();
    const [a,b] = await Promise.all([flow.save(request), flow.save({ content: "synthetic text", kind: "moment_create" })]);
    expect(a).toEqual(b); expect(store.begin).toHaveBeenCalledTimes(1); expect(store.submit).toHaveBeenCalledTimes(1);
  });
  it("does not start another input while a save is active", async () => {
    const { store, flow } = fixture(); const pending = flow.save(request);
    await expect(flow.save({ ...request, content: "different" })).rejects.toThrow("saving_in_progress");
    await pending; expect(store.begin).toHaveBeenCalledTimes(1);
  });
  it("preserves an immutable input snapshot across async preparation", async () => {
    const { store, flow } = fixture(); const r = { ...request };
    const promise = flow.save(r); r.content = "changed after click"; await promise;
    expect(store.submit).toHaveBeenCalledWith("handle-one", request);
  });
  it("does not replay a save after an unknown transport result", async () => {
    const { store, flow } = fixture(); vi.mocked(store.submit).mockRejectedValueOnce(new Error("reply lost"));
    await expect(flow.save(request)).rejects.toThrow(); expect(flow.business.state).toBe("unknown");
    await Promise.resolve(); expect(store.submit).toHaveBeenCalledTimes(1);
  });
  it("keeps an explicit not_applied result distinct from saved and unknown without replay", async () => {
    const { store, flow } = fixture();
    const refused: Receipt = { ...saved, state: "not_applied", result_id: null, revision: null };
    vi.mocked(store.submit).mockResolvedValueOnce(refused);
    await expect(flow.save(request)).resolves.toEqual(refused);
    expect(flow.business).toEqual({ state: "not_applied", result: refused });
    expect(store.begin).toHaveBeenCalledTimes(1); expect(store.submit).toHaveBeenCalledTimes(1);
  });
  it("does not call submit if begin is refused", async () => {
    const { store, flow } = fixture(); vi.mocked(store.begin).mockRejectedValueOnce(new Error("blocked"));
    await expect(flow.save(request)).rejects.toThrow(); expect(store.submit).not.toHaveBeenCalled(); expect(flow.business.state).toBe("idle");
  });
  it("keeps the business result saved when a receipt DELETE has not committed", async () => {
    const { store, flow } = fixture(); await flow.save(request);
    vi.mocked(store.acknowledge).mockRejectedValueOnce(new Error("before DELETE"));
    await flow.closeReceipt(saved); expect(flow.closures.get(saved.op_id)).toBe("pending_confirmation");
    await flow.checkClosure(saved.op_id); expect(flow.closures.get(saved.op_id)).toBe("receipt_present"); expect(flow.business.state).toBe("saved");
  });
  it("accepts not_found after committed DELETE/reply loss, without replay or receipt recreation", async () => {
    const { store, flow } = fixture(); await flow.save(request);
    vi.mocked(store.acknowledge).mockImplementationOnce(async () => {
      vi.mocked(store.status).mockResolvedValue({ ...saved, state: "not_found", result_id: null, revision: null });
      throw new Error("DELETE committed, response lost");
    });
    await flow.closeReceipt(saved); expect(flow.closures.get(saved.op_id)).toBe("pending_confirmation");
    await flow.checkClosure(saved.op_id); expect(flow.closures.get(saved.op_id)).toBe("not_found"); expect(flow.business).toEqual({ state: "saved", result: saved });
    expect(store.submit).toHaveBeenCalledTimes(1); expect(store.acknowledge).toHaveBeenCalledTimes(1);
    await flow.save({ ...request, content: "an intentional new operation" }); expect(store.begin).toHaveBeenCalledTimes(2);
  });
  it("keeps closure pending when status read fails", async () => {
    const { store, flow } = fixture(); await flow.save(request);
    vi.mocked(store.acknowledge).mockRejectedValueOnce(new Error("unknown")); await flow.closeReceipt(saved);
    vi.mocked(store.status).mockRejectedValueOnce(new Error("read failed")); await flow.checkClosure(saved.op_id);
    expect(flow.closures.get(saved.op_id)).toBe("pending_confirmation"); expect(flow.business.state).toBe("saved");
  });
  it("does not confuse a failed pre-closure read with a failed business save", async () => {
    const { store, flow } = fixture(); await flow.save(request);
    vi.mocked(store.status).mockRejectedValueOnce(new Error("read failed"));
    await flow.closeReceipt(saved); expect(store.acknowledge).not.toHaveBeenCalled();
    expect(flow.closures.get(saved.op_id)).toBe("pending_confirmation"); expect(flow.business.state).toBe("saved");
  });
  it("an explicit new intent preserves the previous unknown and does not itself submit", async () => {
    const { store, flow } = fixture(); vi.mocked(store.submit).mockRejectedValueOnce(new Error("unknown"));
    await expect(flow.save(request)).rejects.toThrow(); flow.beginNewIntent();
    expect(flow.priorUnknown).toBe(true); expect(flow.business.state).toBe("idle"); expect(store.submit).toHaveBeenCalledTimes(1);
    await flow.save({ ...request, content: "new explicit intent" }); expect(store.begin).toHaveBeenCalledTimes(2);
  });
  it.each(["unknown", "in_progress", "not_found"] as const)("does not acknowledge %s", async state => {
    const { store, flow } = fixture(); const r = { ...saved, state }; vi.mocked(store.status).mockResolvedValue(r);
    await flow.closeReceipt(r); expect(store.acknowledge).not.toHaveBeenCalled();
  });
  it("requires a new confirmation if the terminal result changed", async () => {
    const { store, flow } = fixture(); vi.mocked(store.status).mockResolvedValue({ ...saved, state: "committed_result_removed", result_id: null, revision: null });
    await flow.closeReceipt(saved); expect(store.acknowledge).not.toHaveBeenCalled(); expect(flow.closures.get(saved.op_id)).toBe("pending_confirmation");
  });
  it("never treats not_found as a failed business save", async () => {
    const { store, flow } = fixture(); vi.mocked(store.submit).mockResolvedValue({ ...saved, state: "not_found" });
    await flow.save(request); expect(flow.business.state).toBe("unknown");
  });
});
