package com.lifeos.review.v15.lab.credentials;

import java.util.UUID;

/**
 * Isolated Founder Lab state machine (no 7-day expiry lock or 48-call brick wall).
 * Still preserves explicit enable/disable, local cumulative send counter, and
 * crash-safe pending confirmation so failed or unknown transmissions never auto-retry.
 */
final class LabPolicy {
    final String installation;
    int used;
    boolean pending;

    LabPolicy() {
        installation = UUID.randomUUID().toString().replace("-", "");
    }

    LabPolicy(String record) {
        String[] p = record.split("\\|", -1);
        require(p.length == 4 && "lab1".equals(p[0]) && p[1].matches("[0-9a-f]{32}"));
        installation = p[1];
        used = Integer.parseInt(p[2]);
        require(p[3].equals("0") || p[3].equals("1"));
        pending = p[3].equals("1");
        require(used >= 0);
        require(used > 0 || !pending);
    }

    String record() {
        return "lab1|" + installation + "|" + used + "|" + (pending ? 1 : 0);
    }

    static boolean validSha256(String value) {
        return value != null && value.matches("[0-9a-f]{64}");
    }

    static String readiness(LabPolicy state, boolean active) {
        if (state.pending) return "pending";
        return active ? "enabled" : "disabled";
    }

    void reserve() {
        require(!pending && used < Integer.MAX_VALUE);
        used++;
        pending = true;
    }

    static void settle(LabPolicy state, String activeId, int reservation) {
        require(reservation > 0 && state.installation.equals(activeId)
                && state.pending && state.used == reservation);
        state.pending = false;
    }

    static void resume(LabPolicy state, int displayedUsed, boolean displayedPending) {
        require(state.used == displayedUsed && state.pending == displayedPending);
        state.pending = false;
    }

    static void require(boolean condition) {
        if (!condition) throw new SecurityException();
    }
}
