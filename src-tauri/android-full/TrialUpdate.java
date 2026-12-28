package com.lifeos.review.v15.core.credentials;

import static com.lifeos.review.v15.core.credentials.TrialPolicy.require;

/** U1 may only resume the already-issued vc22 trial. No issuance or fresh state. */
final class TrialUpdate {
    private TrialUpdate() {}

    static void requireUpdate(String pkg, int version, String name, long first, long updated, long now) {
        require("com.lifeos.review.v15.core".equals(pkg) && version == 23 && "0.4.4".equals(name));
        require(first >= TrialPolicy.START && first < updated && updated <= now && updated < TrialPolicy.END);
    }

    // Called only on authenticated bytes. The caller also verifies the original
    // issuer proof and the monotonic clock before exposing or advancing state.
    static TrialPolicy restore(String record) {
        TrialPolicy state = new TrialPolicy(record);
        require(record.equals(state.record()) && state.grant.matches("[A-Za-z0-9_-]{90,100}"));
        // The initial question and rejected follow-up both consumed a reservation.
        require(state.used >= 2);
        return state;
    }

    static void resume(TrialPolicy state, int displayedUsed, boolean displayedPending) {
        require(state.used == displayedUsed && state.pending == displayedPending);
        require(state.used >= 2 && state.used < TrialPolicy.LIMIT);
        state.pending = false;
    }
}
