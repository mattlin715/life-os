package com.lifeos.review.v15.core.credentials;

import java.nio.charset.StandardCharsets;
import java.security.KeyFactory;
import java.security.Signature;
import java.security.spec.X509EncodedKeySpec;
import java.util.UUID;

/** One offline approval per installation. Only public data goes into this APK. */
final class TrialPolicy {
    static final long START = 1798385580000L;
    static final long END = START + 7L * 86400000L;
    static final int LIMIT = 48;
    static final String ISSUER = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEaRRKxzB/0ZKTcbLq2yKToqTIQpizYXomzxV6amVwpdg9hEZDp4nJfspbqLlKMmnH55cQEs3LYeUKa2dq780Tug==";
    final String installation;
    String grant = "";
    long wall, tick;
    int boot, used;
    boolean pending;

    TrialPolicy() {
        installation = UUID.randomUUID().toString().replace("-", "");
    }

    TrialPolicy(String record) {
        String[] p = record.split("\\|", -1);
        require(p.length == 7 && p[0].matches("[0-9a-f]{32}"));
        installation = p[0];
        grant = p[1];
        wall = Long.parseLong(p[2]);
        tick = Long.parseLong(p[3]);
        boot = Integer.parseInt(p[4]);
        used = Integer.parseInt(p[5]);
        require(p[6].equals("0") || p[6].equals("1"));
        pending = p[6].equals("1");
        require(used >= 0 && used <= LIMIT && wall >= START && wall < END && tick >= 0 && boot >= 0);
        require(used == 0 ? !pending : !grant.isEmpty());
    }

    String record() {
        return installation+"|"+grant+"|"+wall+"|"+tick+"|"+boot+"|"+used+"|"+(pending ? 1 : 0);
    }

    void checkClock(long now, long elapsed, int boots) {
        require(now >= START && now < END && now >= wall && boots >= boot && elapsed >= 0);
        if (wall != 0 && boots == boot) {
            require(elapsed >= tick && Math.abs((now-wall) - (elapsed-tick)) <= 30000);
        }
        wall = now;
        tick = elapsed;
        boot = boots;
    }

    void verify(byte[] publicKey, byte[] proof) throws Exception {
        Signature verifier = Signature.getInstance("SHA256withECDSA");
        verifier.initVerify(KeyFactory.getInstance("EC").generatePublic(new X509EncodedKeySpec(publicKey)));
        verifier.update(("lifeos-14b-vc22-15004|" + START + "|" + END + "|" + LIMIT + "|" + installation)
                .getBytes(StandardCharsets.US_ASCII));
        require(verifier.verify(proof));
    }

    void reserve() {
        require(!grant.isEmpty() && !pending && used < LIMIT);
        used++;
        pending = true;
    }

    static void require(boolean condition) {
        if (!condition) throw new SecurityException();
    }
}
