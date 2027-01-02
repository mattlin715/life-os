package com.lifeos.review.v15.lab.credentials;

public final class LabPolicyTest {
    interface Check { void run(); }
    static int refused;

    static void reject(Check action) {
        try { action.run(); }
        catch (SecurityException | NumberFormatException expected) { refused++; return; }
        throw new AssertionError("expected refusal");
    }

    public static void main(String[] args) {
        LabPolicy s = new LabPolicy();
        assert s.installation.matches("[0-9a-f]{32}");
        assert s.used == 0 && !s.pending;
        assert "disabled".equals(LabPolicy.readiness(s, false));
        assert "enabled".equals(LabPolicy.readiness(s, true));

        String raw = s.record();
        LabPolicy restored = new LabPolicy(raw);
        assert raw.equals(restored.record());

        // Exercise >48 reservations (confirming no 48-call brick wall while keeping pending safety).
        for (int i = 1; i <= 60; i++) {
            s.reserve();
            assert s.used == i && s.pending;
            assert "pending".equals(LabPolicy.readiness(s, true));
            assert "pending".equals(LabPolicy.readiness(s, false));
            reject(() -> s.reserve()); // cannot reserve while pending
            if (i % 10 == 0) {
                // Simulate crash/unknown recovery requiring explicit manual resume with matching counts.
                final int count = i;
                reject(() -> LabPolicy.resume(s, count - 1, true));
                reject(() -> LabPolicy.resume(s, count, false));
                LabPolicy.resume(s, count, true);
                assert !s.pending && s.used == count;
            } else {
                LabPolicy.settle(s, s.installation, i);
                assert !s.pending && s.used == i;
            }
        }
        assert s.used == 60 && !s.pending;

        // Tamper and malformed record rejections.
        String id = s.installation;
        reject(() -> new LabPolicy(""));
        reject(() -> new LabPolicy("lab2|" + id + "|0|0"));
        reject(() -> new LabPolicy("lab1|short|0|0"));
        reject(() -> new LabPolicy("lab1|" + id + "|-1|0"));
        reject(() -> new LabPolicy("lab1|" + id + "|0|1")); // pending with 0 used invalid
        reject(() -> new LabPolicy("lab1|" + id + "|1|2"));
        reject(() -> new LabPolicy("lab1|" + id + "|1|0|extra"));

        // Wrong installation / reservation settle rejections.
        s.reserve();
        reject(() -> LabPolicy.settle(s, "00000000000000000000000000000000", s.used));
        reject(() -> LabPolicy.settle(s, id, s.used - 1));
        reject(() -> LabPolicy.settle(s, id, 0));
        LabPolicy.settle(s, id, s.used);

        // Signer SHA-256 format checks.
        assert !LabPolicy.validSha256(null);
        assert !LabPolicy.validSha256("");
        assert !LabPolicy.validSha256("e7e995b7");
        assert !LabPolicy.validSha256("E7E995B7C0B8E4C13238172E37D07B7EF4875E27C4F1DA2C9A45C204C9A5858E");
        assert LabPolicy.validSha256("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef");

        assert refused == 82 : "expected 82 refusals, got " + refused;
        System.out.println("PASS LabPolicy fresh init, >48 sends, crash-safe pending/resume, signer SHA-256 validation, " + refused + " negative checks.");
    }
}
