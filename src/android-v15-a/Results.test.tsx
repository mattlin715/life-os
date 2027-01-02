import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { Results } from "./Results";
import { AFlow } from "./flow";
import type { AClient, Operation } from "./client";

function makeFlow() {
  const store = {
    begin: vi.fn(),
    submit: vi.fn(),
    status: vi.fn(),
    acknowledge: vi.fn(async () => ({ closure: "closed" as const })),
    abandon: vi.fn(),
  } as unknown as AClient;
  return new AFlow(store);
}

function op(
  id: string,
  kind: Operation["kind"],
  state: Operation["view"]["state"],
): Operation {
  return {
    kind,
    prepared_at: "2026-11-02T12:00:00Z",
    settled_at: state === "unknown" ? null : "2026-11-02T12:00:01Z",
    view: { op_id: id, state, result_id: null, revision: null },
  };
}

describe("Results receipt labels and batch terminal closure UI", () => {
  it("renders Chinese labels for p4_* kinds and shows batch clear for completed receipts", () => {
    const flow = makeFlow();
    const operations: Operation[] = [
      op("op-1", "p4_consume", "committed_current"),
      op("op-2", "p4_settle", "committed_current"),
      op("op-3", "set_preferences", "committed_current"),
    ];
    const html = renderToStaticMarkup(
      <Results
        operations={operations}
        flow={flow}
        open={vi.fn()}
        run={vi.fn()}
        busy={false}
      />,
    );
    expect(html).toContain("登記一次一起回看送出");
    expect(html).toContain("記錄一起回看結果");
    expect(html).toContain("更新設定");
    expect(html).toContain("上限 64 筆");
    expect(html).toContain('data-act="acknowledge-all-terminal"');
    expect(html).toContain("全部已核對，一次清除已完成的紀錄（3 筆）");
  });

  it("separates pending/unknown receipts from completed batch count", () => {
    const flow = makeFlow();
    const operations: Operation[] = [
      op("op-pending", "moment_create", "unknown"),
      op("op-done", "p4_consume", "committed_current"),
    ];
    const html = renderToStaticMarkup(
      <Results
        operations={operations}
        flow={flow}
        open={vi.fn()}
        run={vi.fn()}
        busy={false}
      />,
    );
    expect(html).toContain("目前有 1 筆尚未確認的保存操作");
    expect(html).toContain("核對這次保存");
    expect(html).toContain("全部已核對，一次清除已完成的紀錄（1 筆）");
  });

  it("omits batch clear button when only unknown/in_progress operations exist", () => {
    const flow = makeFlow();
    const operations: Operation[] = [
      op("op-pending", "moment_create", "unknown"),
    ];
    const html = renderToStaticMarkup(
      <Results
        operations={operations}
        flow={flow}
        open={vi.fn()}
        run={vi.fn()}
        busy={false}
      />,
    );
    expect(html).not.toContain('data-act="acknowledge-all-terminal"');
  });

  it("summarizes multiple closed receipts into one status panel while keeping exact single-close wording", () => {
    const flow = makeFlow();
    flow.closures.set("op-1", "closed");
    const one = renderToStaticMarkup(
      <Results
        operations={[]}
        flow={flow}
        open={vi.fn()}
        run={vi.fn()}
        busy={false}
      />,
    );
    expect(one).toContain("這次確認已完成，原保存結果不變。");

    flow.closures.set("op-2", "closed");
    const two = renderToStaticMarkup(
      <Results
        operations={[]}
        flow={flow}
        open={vi.fn()}
        run={vi.fn()}
        busy={false}
      />,
    );
    expect(two).toContain("已完成確認並清除 2 筆收據，原保存結果不變。");
  });
});
