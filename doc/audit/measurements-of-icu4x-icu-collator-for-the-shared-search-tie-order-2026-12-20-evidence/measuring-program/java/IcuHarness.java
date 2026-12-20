import com.ibm.icu.text.CollationKey;
import com.ibm.icu.text.Collator;
import java.io.BufferedOutputStream;
import java.io.DataOutputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;

public final class IcuHarness {
    private static final class SortResult {
        final Integer[] order;
        final CollationKey[] keys;

        SortResult(Integer[] order, CollationKey[] keys) {
            this.order = order;
            this.keys = keys;
        }
    }

    private static Collator makeCollator() {
        Collator collator = Collator.getInstance(Locale.ROOT);
        collator.setStrength(Collator.PRIMARY);
        collator.setDecomposition(Collator.CANONICAL_DECOMPOSITION);
        return collator;
    }

    private static String[] readNames(String path) throws IOException {
        List<String> lines = Files.readAllLines(Path.of(path), StandardCharsets.UTF_8);
        return lines.toArray(new String[0]);
    }

    private static int compareCodePoints(String left, String right) {
        int i = 0;
        int j = 0;
        while (i < left.length() && j < right.length()) {
            int leftPoint = left.codePointAt(i);
            int rightPoint = right.codePointAt(j);
            if (leftPoint != rightPoint) {
                return Integer.compare(leftPoint, rightPoint);
            }
            i += Character.charCount(leftPoint);
            j += Character.charCount(rightPoint);
        }
        return Integer.compare(left.length() - i, right.length() - j);
    }

    private static SortResult sortOnce(Collator collator, String[] names, int n) {
        CollationKey[] keys = new CollationKey[n];
        for (int index = 0; index < n; index++) {
            keys[index] = collator.getCollationKey(names[index]);
        }
        Integer[] order = new Integer[n];
        for (int index = 0; index < n; index++) {
            order[index] = index;
        }
        Arrays.sort(order, (left, right) -> {
            int byKey = keys[left].compareTo(keys[right]);
            if (byKey != 0) {
                return byKey;
            }
            int byName = compareCodePoints(names[left], names[right]);
            if (byName != 0) {
                return byName;
            }
            return Integer.compare(left, right);
        });
        return new SortResult(order, keys);
    }

    private static long checksumKeys(CollationKey[] keys) {
        long hash = 0xcbf29ce484222325L;
        long total = 0;
        for (CollationKey key : keys) {
            byte[] bytes = key.toByteArray();
            total += bytes.length;
            for (byte value : bytes) {
                hash ^= value & 0xffL;
                hash *= 0x00000100000001b3L;
            }
        }
        return hash ^ total;
    }

    private static long checksumOrder(Integer[] order) {
        long hash = 0xcbf29ce484222325L;
        for (Integer index : order) {
            hash ^= index.longValue();
            hash *= 0x00000100000001b3L;
        }
        return hash;
    }

    private static void measure(String namesPath, int round, int repeats500, int repeats100k)
            throws IOException {
        String[] names = readNames(namesPath);
        Collator collator = makeCollator();

        int warmLength = Math.min(names.length, 10_000);
        CollationKey[] warmKeys = new CollationKey[warmLength];
        for (int index = 0; index < warmLength; index++) {
            warmKeys[index] = collator.getCollationKey(names[index]);
        }
        if (warmKeys.length > 0 && warmKeys[0] == null) {
            throw new AssertionError("warmup key missing");
        }

        long keyStart = System.nanoTime();
        CollationKey[] keys = new CollationKey[names.length];
        for (int index = 0; index < names.length; index++) {
            keys[index] = collator.getCollationKey(names[index]);
        }
        long keyElapsed = System.nanoTime() - keyStart;
        long keyValue = checksumKeys(keys);
        System.out.printf(
                "TIMING arm=icu4j task=keygen names=%d round=%d elapsed_ns=%d value=%d%n",
                names.length, round, keyElapsed, keyValue);
        keys = null;

        measureSort(collator, names, 500, repeats500, round);
        measureSort(collator, names, 100_000, repeats100k, round);
    }

    private static void measureSort(
            Collator collator, String[] names, int n, int repeats, int round) {
        int warmRepeats = repeats > 10 ? 20 : 1;
        for (int iteration = 0; iteration < warmRepeats; iteration++) {
            SortResult result = sortOnce(collator, names, n);
            if (result.order.length != n) {
                throw new AssertionError("warmup sort length");
            }
        }
        long total = 0;
        SortResult last = null;
        for (int iteration = 0; iteration < repeats; iteration++) {
            long start = System.nanoTime();
            last = sortOnce(collator, names, n);
            total += System.nanoTime() - start;
        }
        long value = checksumOrder(last.order) ^ checksumKeys(last.keys);
        long elapsed = total / repeats;
        System.out.printf(
                "TIMING arm=icu4j task=sort names=%d round=%d elapsed_ns=%d total_ns=%d repeats=%d value=%d%n",
                n, round, elapsed, total, repeats, value);
    }

    private static void order(String namesPath, String outPath) throws IOException {
        String[] names = readNames(namesPath);
        Collator collator = makeCollator();
        long start = System.nanoTime();
        SortResult result = sortOnce(collator, names, names.length);
        long elapsed = System.nanoTime() - start;
        long value = checksumOrder(result.order);
        try (DataOutputStream output =
                new DataOutputStream(new BufferedOutputStream(new FileOutputStream(outPath)))) {
            for (Integer index : result.order) {
                output.writeInt(index.intValue());
            }
        }
        System.out.printf(
                "ORDER arm=icu4j names=%d elapsed_ns=%d value=%d out=%s%n",
                names.length, elapsed, value, outPath);
    }

    private static void version() throws Exception {
        Class<?> versionInfo = Class.forName("com.ibm.icu.util.VersionInfo");
        for (Field field : versionInfo.getFields()) {
            if (Modifier.isStatic(field.getModifiers())) {
                System.out.println("ICU4J_FIELD " + field.getName() + " " + field.get(null));
            }
        }
        for (Method method : versionInfo.getMethods()) {
            if (Modifier.isStatic(method.getModifiers()) && method.getParameterCount() == 0) {
                System.out.println("ICU4J_METHOD " + method.getName() + " " + method.invoke(null));
            }
        }
        Class<?> uCharacter = Class.forName("com.ibm.icu.lang.UCharacter");
        for (Method method : uCharacter.getMethods()) {
            if (Modifier.isStatic(method.getModifiers())
                    && method.getName().equals("getUnicodeVersion")
                    && method.getParameterCount() == 0) {
                System.out.println("ICU4J_UNICODE " + method.invoke(null));
            }
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length < 1) {
            throw new IllegalArgumentException("usage: IcuHarness <version|measure|order> ...");
        }
        switch (args[0]) {
            case "version" -> version();
            case "measure" -> {
                String arm = args[1];
                if (!arm.equals("icu4j")) {
                    throw new IllegalArgumentException("unknown arm " + arm);
                }
                measure(
                        args[2],
                        Integer.parseInt(args[3]),
                        Integer.parseInt(args[4]),
                        Integer.parseInt(args[5]));
            }
            case "order" -> order(args[1], args[2]);
            default -> throw new IllegalArgumentException("unknown command " + args[0]);
        }
    }
}
