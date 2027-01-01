package com.lifeos.review.v15.core.credentials;

import java.security.KeyPairGenerator;
import java.security.Signature;
import java.util.Base64;
import static java.nio.charset.StandardCharsets.US_ASCII;

/** No Android, files, production credentials, clock changes or real requests. */
public final class TrialUpdateTest {
    interface Check { void run() throws Exception; }
    static int refused;
    static void reject(Check action) throws Exception {
        try { action.run(); }
        catch (SecurityException | java.security.GeneralSecurityException expected) { refused++; return; }
        throw new AssertionError("expected refusal");
    }

    public static void main(String[] args) throws Exception {
        long start = TrialPolicy.START;
        long updated = start + 5000;
        String pkg = "com.lifeos.review.v15.core";
        TrialUpdate.requireUpdate(pkg,27,"0.4.8",start,updated,updated);
        reject(() -> TrialUpdate.requireUpdate(pkg,27,"0.4.8",updated,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,27,"0.4.8",start-1,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,27,"0.4.8",start,updated,updated-1));
        reject(() -> TrialUpdate.requireUpdate(pkg,26,"0.4.8",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,27,"0.4.7",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg+".other",27,"0.4.8",start,updated,updated));

        reject(() -> TrialUpdate.requireUpdate(pkg,25,"0.4.6",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,26,"0.4.7",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,23,"0.4.4",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,22,"0.4.3",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,24,"0.4.5",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,28,"0.4.8",start,updated,updated));
        reject(() -> TrialUpdate.requireUpdate(pkg,27,"0.4.8",start,TrialPolicy.END,TrialPolicy.END));

        String id = "a".repeat(32);
        var generator = KeyPairGenerator.getInstance("EC");
        generator.initialize(256);
        var pair = generator.generateKeyPair();
        var signer = Signature.getInstance("SHA256withECDSA");
        signer.initSign(pair.getPrivate());
        signer.update(("lifeos-14b-vc22-15004|1798385580000|1798990380000|48|" + id).getBytes(US_ASCII));
        byte[] proof = signer.sign(), pub = pair.getPublic().getEncoded();
        String code = Base64.getUrlEncoder().withoutPadding().encodeToString(proof);
        String prefix = id+"|"+code+"|"+(start+2000)+"|4000|1|";
        String v22 = prefix+"2|1";
        // U1 has the same original grant, including when an attempt is unresolved.
        for (int count=2; count<=48; ++count) {
            for (int pending=0; pending<=1; ++pending) {
                String record = prefix+count+"|"+pending;
                TrialPolicy previous = TrialUpdate.restore(record);
                previous.verify(pub,proof);
                if (!previous.record().equals(record)) throw new AssertionError();
                for (boolean active : new boolean[]{true,false}) {
                    String expected = count==48 ? "exhausted" : pending==1 ? "pending" : active ? "enabled" : "disabled";
                    if (!TrialUpdate.readiness(previous,active).equals(expected)
                            || !previous.record().equals(record)) throw new AssertionError();
                }
                if (pending==1 || count==48) reject(previous::reserve);
            }
        }
        TrialPolicy continuous = TrialUpdate.restore(prefix+"2|0");
        for (int i=3; i<=48; ++i) {
            continuous.reserve();
            final int reserved = continuous.used;
            TrialPolicy inFlight = TrialUpdate.restore(continuous.record());
            reject(() -> TrialUpdate.settle(inFlight, id, 0));
            reject(() -> TrialUpdate.settle(inFlight, id, reserved-1));
            reject(() -> TrialUpdate.settle(inFlight, "other", reserved));
            reject(inFlight::reserve);
            if (!inFlight.pending || inFlight.used != i) throw new AssertionError();
            TrialUpdate.settle(inFlight, id, reserved);
            reject(() -> TrialUpdate.settle(inFlight, id, reserved));
            if (inFlight.pending || inFlight.used!=i) throw new AssertionError();
            continuous = TrialUpdate.restore(inFlight.record());
        }
        reject(continuous::reserve);
        TrialPolicy s = TrialUpdate.restore(v22);
        s.verify(pub,proof);
        if (!s.record().equals(v22) || !s.pending || s.used!=2) throw new AssertionError();
        reject(s::reserve);
        reject(() -> TrialUpdate.restore(prefix+"0|0"));
        reject(() -> TrialUpdate.restore(prefix+"1|1"));
        reject(() -> TrialUpdate.restore(v22.replace(code,"")));
        reject(() -> TrialUpdate.restore(v22.replace(id,"b".repeat(32))).verify(pub,proof));
        reject(() -> TrialUpdate.restore(v22).verify(Base64.getDecoder().decode(TrialPolicy.ISSUER),proof));
        reject(() -> TrialUpdate.resume(TrialUpdate.restore(v22),1,true));
        reject(() -> TrialUpdate.resume(TrialUpdate.restore(v22),2,false));
        if (!s.pending) throw new AssertionError();
        s.checkClock(updated,7000,1);
        TrialUpdate.resume(s,2,true);
        if (s.pending || s.used!=2 || !s.grant.equals(code)) throw new AssertionError();
        for (int i=3; i<=48; i++) {
            s.reserve();
            TrialPolicy reloaded = TrialUpdate.restore(s.record());
            reloaded.verify(pub,proof);
            if (!reloaded.pending || reloaded.used!=i) throw new AssertionError();
            reject(reloaded::reserve);
            if (i<48) TrialUpdate.resume(reloaded,i,true);
            s = reloaded;
        }
        TrialPolicy last = s;
        reject(() -> TrialUpdate.resume(last,48,true));
        reject(last::reserve);
        reject(() -> last.checkClock(TrialPolicy.END,8000,2));
        reject(() -> TrialUpdate.restore(prefix+"49|1"));
        System.out.println("PASS vc27 with vc26 state and original vc22 sealed payload format, pending, restart, original clock and 2..48 continuity, "+refused+" refusals. Disposable test identity only.");
    }
}
