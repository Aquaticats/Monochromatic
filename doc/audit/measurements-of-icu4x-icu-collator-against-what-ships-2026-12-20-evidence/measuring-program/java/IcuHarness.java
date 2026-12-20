import com.ibm.icu.lang.UCharacter;
import com.ibm.icu.text.CollationKey;
import com.ibm.icu.text.Collator;
import com.ibm.icu.util.VersionInfo;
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
import java.util.Random;

public final class IcuHarness {
    /** Number of ASCII code points, the size of the weight table (AsciiCollation.kt). */
    private static final int ASCII_COUNT = 0x80;
    /** Weight stored for a character the collator ignores at primary strength. */
    private static final int IGNORED = -1;
    /** Mask that reads a signed byte as an unsigned value. */
    private static final int BYTE_MASK = 0xFF;
    /** Seed of the validation strings, fixed so a failure repeats. */
    private static final long VALIDATION_SEED = 12_345L;
    /** Number of random strings in the validation battery. */
    private static final int VALIDATION_STRINGS = 400;
    /** Number of random strings each sample is compared with, besides single characters. */
    private static final int VALIDATION_PEERS = 60;
    /** Longest random validation string. */
    private static final int VALIDATION_MAX_LENGTH = 7;
    /** Characters of the random validation strings. */
    private static final String VALIDATION_ALPHABET =
            "aAbBcCzZ019 -_.([/'\"!#&+~\u0001\t\n";

    /** One Android shipped arm: ICU4J primary collator plus AsciiCollation shortcut. */
    private static final class AndroidArm {
        final Collator collator;
        final int[] weights;
        final boolean usable;

        AndroidArm() {
            this.collator = makeCollator();
            this.weights = computeWeights(collator);
            this.usable = validate(collator, weights);
        }

        int nonIgnoredCount() {
            int count = 0;
            for (int weight : weights) {
                if (weight != IGNORED) {
                    count += 1;
                }
            }
            return count;
        }

        byte[] keyOf(String name) {
            if (!usable) {
                return null;
            }
            byte[] key = new byte[name.length()];
            int size = 0;
            for (int position = 0; position < name.length(); position++) {
                char unit = name.charAt(position);
                if (unit >= ASCII_COUNT) {
                    return null;
                }
                int weight = weights[unit];
                if (weight != IGNORED) {
                    key[size] = (byte) weight;
                    size += 1;
                }
            }
            return Arrays.copyOf(key, size);
        }
    }

    private static final class Candidate {
        final String name;
        final int index;
        final byte[] ascii;
        CollationKey collationKey;

        Candidate(String name, int index, byte[] ascii) {
            this.name = name;
            this.index = index;
            this.ascii = ascii;
        }
    }

    private static final class SortResult {
        final Integer[] order;

        SortResult(Integer[] order) {
            this.order = order;
        }
    }

    private static Collator makeCollator() {
        Collator collator = Collator.getInstance(Locale.ROOT);
        collator.setStrength(Collator.PRIMARY);
        collator.setDecomposition(Collator.CANONICAL_DECOMPOSITION);
        return collator;
    }

    private static int[] computeWeights(Collator collator) {
        Integer[] ordered = new Integer[ASCII_COUNT];
        int count = 0;
        for (int code = 0; code < ASCII_COUNT; code++) {
            String text = String.valueOf((char) code);
            if (collator.compare(text, "") != 0) {
                ordered[count] = code;
                count += 1;
            }
        }
        Integer[] kept = Arrays.copyOf(ordered, count);
        Arrays.sort(kept, (left, right) -> collator.compare(
                String.valueOf((char) left.intValue()),
                String.valueOf((char) right.intValue())));
        int[] table = new int[ASCII_COUNT];
        Arrays.fill(table, IGNORED);
        int weight = 0;
        for (int position = 0; position < kept.length; position++) {
            if (position > 0 && collator.compare(
                    String.valueOf((char) kept[position - 1].intValue()),
                    String.valueOf((char) kept[position].intValue())) != 0) {
                weight += 1;
            }
            table[kept[position].intValue()] = weight;
        }
        return table;
    }

    private static boolean validate(Collator collator, int[] weights) {
        String[] singles = new String[ASCII_COUNT];
        for (int code = 0; code < ASCII_COUNT; code++) {
            singles[code] = String.valueOf((char) code);
        }
        Random random = new Random(VALIDATION_SEED);
        String[] mixed = new String[VALIDATION_STRINGS];
        for (int index = 0; index < VALIDATION_STRINGS; index++) {
            char[] chars = new char[random.nextInt(VALIDATION_MAX_LENGTH + 1)];
            for (int position = 0; position < chars.length; position++) {
                chars[position] = VALIDATION_ALPHABET.charAt(
                        random.nextInt(VALIDATION_ALPHABET.length()));
            }
            mixed[index] = new String(chars);
        }
        String[] lefts = new String[singles.length + mixed.length];
        System.arraycopy(singles, 0, lefts, 0, singles.length);
        System.arraycopy(mixed, 0, lefts, singles.length, mixed.length);
        String[] peers = new String[singles.length + VALIDATION_PEERS];
        System.arraycopy(singles, 0, peers, 0, singles.length);
        System.arraycopy(mixed, 0, peers, singles.length, VALIDATION_PEERS);
        for (String left : lefts) {
            for (String right : peers) {
                if (Integer.signum(collator.compare(left, right)) != Integer.signum(
                        compareUnsignedBytes(
                                keyForValidation(left, weights), keyForValidation(right, weights)))) {
                    return false;
                }
            }
        }
        return true;
    }

    private static byte[] keyForValidation(String sample, int[] weights) {
        byte[] key = new byte[sample.length()];
        int size = 0;
        for (int position = 0; position < sample.length(); position++) {
            char unit = sample.charAt(position);
            if (weights[unit] != IGNORED) {
                key[size] = (byte) weights[unit];
                size += 1;
            }
        }
        return Arrays.copyOf(key, size);
    }

    private static int compareUnsignedBytes(byte[] left, byte[] right) {
        int shared = Math.min(left.length, right.length);
        for (int position = 0; position < shared; position++) {
            int difference = (left[position] & BYTE_MASK) - (right[position] & BYTE_MASK);
            if (difference != 0) {
                return difference;
            }
        }
        return left.length - right.length;
    }

    private static CollationKey collationKeyOf(Collator collator, Candidate candidate) {
        CollationKey key = candidate.collationKey;
        if (key == null) {
            key = collator.getCollationKey(candidate.name);
            candidate.collationKey = key;
        }
        return key;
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

    private static Object keyFor(AndroidArm arm, String name) {
        byte[] ascii = arm.keyOf(name);
        if (ascii != null) {
            return ascii;
        }
        return arm.collator.getCollationKey(name);
    }

    private static long checksumKeys(Object[] keys) {
        long hash = 0xcbf29ce484222325L;
        long total = 0;
        for (Object key : keys) {
            byte[] bytes = key instanceof byte[] array
                    ? array
                    : ((CollationKey) key).toByteArray();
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

    private static SortResult sortOnce(AndroidArm arm, String[] names, int n) {
        Candidate[] candidates = new Candidate[n];
        for (int index = 0; index < n; index++) {
            candidates[index] = new Candidate(names[index], index, arm.keyOf(names[index]));
        }
        Integer[] order = new Integer[n];
        for (int index = 0; index < n; index++) {
            order[index] = index;
        }
        Arrays.sort(order, (left, right) -> {
            Candidate candidateLeft = candidates[left];
            Candidate candidateRight = candidates[right];
            int byKey;
            if (candidateLeft.ascii != null && candidateRight.ascii != null) {
                byKey = compareUnsignedBytes(candidateLeft.ascii, candidateRight.ascii);
            } else {
                byKey = collationKeyOf(arm.collator, candidateLeft)
                        .compareTo(collationKeyOf(arm.collator, candidateRight));
            }
            if (byKey != 0) {
                return byKey;
            }
            int byName = compareCodePoints(candidateLeft.name, candidateRight.name);
            if (byName != 0) {
                return byName;
            }
            return Integer.compare(candidateLeft.index, candidateRight.index);
        });
        return new SortResult(order);
    }

    private static void measure(
            String namesPath,
            String sort500Path,
            String sort100kPath,
            int round,
            int repeats500,
            int repeats100k)
            throws IOException {
        String[] names = readNames(namesPath);
        String[] sample500 = readNames(sort500Path);
        String[] sample100k = readNames(sort100kPath);
        AndroidArm arm = new AndroidArm();

        int warmLength = Math.min(names.length, 10_000);
        Object[] warmKeys = new Object[warmLength];
        for (int index = 0; index < warmLength; index++) {
            warmKeys[index] = keyFor(arm, names[index]);
        }
        if (warmKeys.length > 0 && warmKeys[0] == null) {
            throw new AssertionError("warmup key missing");
        }

        long keyStart = System.nanoTime();
        Object[] keys = new Object[names.length];
        for (int index = 0; index < names.length; index++) {
            keys[index] = keyFor(arm, names[index]);
        }
        long keyElapsed = System.nanoTime() - keyStart;
        long keyValue = checksumKeys(keys);
        System.out.printf(
                "TIMING arm=android task=keygen names=%d round=%d elapsed_ns=%d value=%d%n",
                names.length, round, keyElapsed, keyValue);
        keys = null;

        measureSort(arm, sample500, sample500.length, repeats500, round);
        measureSort(arm, sample100k, sample100k.length, repeats100k, round);
    }

    private static void measureSort(
            AndroidArm arm, String[] names, int n, int repeats, int round) {
        int warmRepeats = repeats > 10 ? 20 : 1;
        for (int iteration = 0; iteration < warmRepeats; iteration++) {
            SortResult result = sortOnce(arm, names, n);
            if (result.order.length != n) {
                throw new AssertionError("warmup sort length");
            }
        }
        long total = 0;
        SortResult last = null;
        for (int iteration = 0; iteration < repeats; iteration++) {
            long start = System.nanoTime();
            last = sortOnce(arm, names, n);
            total += System.nanoTime() - start;
        }
        long value = checksumOrder(last.order);
        long elapsed = total / repeats;
        System.out.printf(
                "TIMING arm=android task=sort names=%d round=%d elapsed_ns=%d total_ns=%d repeats=%d value=%d%n",
                n, round, elapsed, total, repeats, value);
    }

    private static void writeOrder(Integer[] order, long elapsed, long value, String armTag,
            int names, String outPath) throws IOException {
        try (DataOutputStream output =
                new DataOutputStream(new BufferedOutputStream(new FileOutputStream(outPath)))) {
            for (Integer index : order) {
                output.writeInt(index.intValue());
            }
        }
        System.out.printf(
                "ORDER arm=%s names=%d elapsed_ns=%d value=%d out=%s%n",
                armTag, names, elapsed, value, outPath);
    }

    private static void order(String namesPath, String outPath) throws IOException {
        String[] names = readNames(namesPath);
        AndroidArm arm = new AndroidArm();
        long start = System.nanoTime();
        SortResult result = sortOnce(arm, names, names.length);
        long elapsed = System.nanoTime() - start;
        long value = checksumOrder(result.order);
        writeOrder(result.order, elapsed, value, "android", names.length, outPath);
    }

    private static void orderIcu4j(String namesPath, String outPath) throws IOException {
        String[] names = readNames(namesPath);
        Collator collator = makeCollator();
        long start = System.nanoTime();
        CollationKey[] keys = new CollationKey[names.length];
        for (int index = 0; index < names.length; index++) {
            keys[index] = collator.getCollationKey(names[index]);
        }
        Integer[] order = new Integer[names.length];
        for (int index = 0; index < names.length; index++) {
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
        long elapsed = System.nanoTime() - start;
        long value = checksumOrder(order);
        writeOrder(order, elapsed, value, "icu4j", names.length, outPath);
    }

    private static void info() {
        AndroidArm arm = new AndroidArm();
        System.out.printf(
                "SHORTCUT arm=android usable=%s ascii_non_ignored=%d ascii_count=%d%n",
                arm.usable, arm.nonIgnoredCount(), ASCII_COUNT);
    }

    private static void version() throws Exception {
        Class<?> versionInfo = VersionInfo.class;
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
        System.out.println("ICU4J_UNICODE " + UCharacter.getUnicodeVersion());
    }

    public static void main(String[] args) throws Exception {
        if (args.length < 1) {
            throw new IllegalArgumentException(
                    "usage: IcuHarness <version|info|measure|order> ...");
        }
        switch (args[0]) {
            case "version" -> version();
            case "info" -> info();
            case "measure" -> measure(
                    args[1],
                    args[2],
                    args[3],
                    Integer.parseInt(args[4]),
                    Integer.parseInt(args[5]),
                    Integer.parseInt(args[6]));
            case "order" -> order(args[1], args[2]);
            case "order-icu4j" -> orderIcu4j(args[1], args[2]);
            default -> throw new IllegalArgumentException("unknown command " + args[0]);
        }
    }
}
