package com.lifeos.review.v15.core.credentials;

import java.nio.charset.StandardCharsets;
import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.Signature;
import java.util.Base64;

public final class TrialPolicyTest {
    interface Check { void run() throws Exception; }
    static int refused;
    static void reject(Check action) throws Exception {
        try { action.run(); }
        catch (SecurityException | java.security.GeneralSecurityException expected) { refused++; return; }
        throw new AssertionError("expected refusal");
    }
    public static void main(String[] args) throws Exception {
        long start = TrialPolicy.START;
        long end = TrialPolicy.END;
        TrialPolicy s = new TrialPolicy();
        reject(() -> s.checkClock(start - 1, 0, 0));
        reject(() -> s.checkClock(end, 0, 0));
        s.checkClock(start, 100, 1);
        reject(() -> s.checkClock(start, 99, 1));
        reject(() -> s.checkClock(start, 100, 0));
        reject(() -> s.checkClock(start + 30001, 100, 1));
        s.checkClock(start + 1000, 1100, 1);
        reject(() -> s.checkClock(start + 999, 1101, 1));
        s.checkClock(start + 2000, 20, 2);
        reject(s::reserve);
        KeyPairGenerator generator = KeyPairGenerator.getInstance("EC");
        generator.initialize(256);
        KeyPair pair = generator.generateKeyPair();
        Signature signer = Signature.getInstance("SHA256withECDSA");
        signer.initSign(pair.getPrivate());
        signer.update(("lifeos-14b-vc22-15004|1798385580000|1798990380000|48|" + s.installation)
                .getBytes(StandardCharsets.US_ASCII));
        byte[] proof = signer.sign();
        byte[] pub = pair.getPublic().getEncoded();
        s.verify(pub, proof);
        reject(() -> new TrialPolicy().verify(pub, proof));
        reject(() -> s.verify(Base64.getDecoder().decode(TrialPolicy.ISSUER), proof));
        s.grant = Base64.getUrlEncoder().withoutPadding().encodeToString(proof);
        if (!s.grant.matches("[A-Za-z0-9_-]{90,100}")) throw new AssertionError();
        TrialPolicy current = s;
        for (int i=1; i<=48; i++) {
            current.reserve();
            current = new TrialPolicy(current.record());
            current.verify(pub, proof);
            if (!current.pending || current.used != i) throw new AssertionError();
            reject(current::reserve);
            current.pending = false;
        }
        reject(current::reserve);
        TrialPolicy last = new TrialPolicy(current.record());
        reject(last::reserve);
        last.checkClock(end - 1, 1000, 3);
        reject(() -> last.checkClock(end, 1001, 3));
        reject(() -> new TrialPolicy(last.record().replace("|48|", "|49|")));
        reject(() -> new TrialPolicy(last.record()+"|unknown"));
        System.out.println("PASS installation, issuer, expiry, rollback, restart, 48 reservations, 49th refused, "+refused+" negative checks. Ephemeral test issuer only.");
    }
}
