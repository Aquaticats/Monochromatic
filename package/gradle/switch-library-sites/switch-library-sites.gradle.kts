// Switches a Gradle build between Maven Central and Google's copy of it by itself, when one of the two does not serve a
// download. README.md beside this file holds the whole behaviour and why Gradle's own settings are not enough.
//
// A build applies it in the first block of its settings file:
//
//     pluginManagement { apply(from = "<path>/switch-library-sites.gradle.kts") }
//
// The same file works as an init script: copied into the `init.d` folder of Gradle's user home under a name ending
// `.init.gradle.kts`, it covers every build of that machine.
//
// It reaches into Gradle's insides, which have no promise to stay as they are. When they are not where this file looks,
// the build goes on as Gradle alone would and prints "library sites: switching is off".

// What:     `import` makes a name usable without its full path. `java.lang.reflect.InvocationHandler` is one method,
//           "somebody called method M with these arguments", part of Java's reflection: reading and calling code by
//           name while the program runs, not while it is compiled. Java's standard library ships it.
// Why:      Gradle's transport types are internal and one of them moved between 9.8.1 and 9.9.3, so this file names them
//           as text. A stand-in object built from a handler needs no compile-time knowledge of them.
//
// In TS you'd write (pseudocode):
// ```ts
// // The "handler" of `new Proxy(target, handler)`, built in, so there is nothing to import.
// ```
import java.lang.reflect.InvocationHandler
// What:     `InvocationTargetException` is the envelope Java puts around whatever a method called by name has thrown.
//           Java's standard library ships it.
// Why:      Gradle decides what to do from the kind of error. The error has to come out of the envelope again, or a
//           refused download would look to Gradle like a fault of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent: a JavaScript method called by name throws its own error.
// ```
import java.lang.reflect.InvocationTargetException
// What:     `java.lang.reflect.Method` describes one method as a value that can be called. Java's standard library
//           ships it.
// Why:      The handler is told which method was called as a `Method` and passes the call on with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // A method is already a value: `const method = target[name];`
// ```
import java.lang.reflect.Method
// What:     `java.lang.reflect.Proxy` makes, while the program runs, an object that claims to implement an interface
//           and sends every call to one handler. Java's standard library ships it.
// Why:      The stand-ins Gradle gets in place of its own transport objects are made with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // `new Proxy(target, handler)`, built in, so there is nothing to import.
// ```
import java.lang.reflect.Proxy
// What:     `java.net.URI` is a parsed web address. Java's standard library ships it; its sibling `java.net.URL` can
//           open connections and compares addresses by asking the name server, so `URI` is the usual one.
// Why:      Gradle names each download with an address, and switching a download means building another one.
//
// In TS you'd write (pseudocode):
// ```ts
// // `new URL(text)`, built in, so there is nothing to import.
// ```
import java.net.URI
// What:     `AtomicInteger` is a whole number several threads may change at once without losing a change. Java's
//           standard library ships it.
// Why:      Gradle downloads in parallel, and the downloads share one count of refusals. A plain number would need a
//           lock.
//
// In TS you'd write (pseudocode):
// ```ts
// // `let count = 0;` is enough there: JavaScript runs one thread.
// ```
import java.util.concurrent.atomic.AtomicInteger
// What:     `org.gradle.api.logging.Logging` hands out loggers. It is part of Gradle's public programming interface.
// Why:      This file runs in a settings file and as an init script, and a logger asked for by name is there in both.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getLogger } from 'gradle';
// ```
import org.gradle.api.logging.Logging

// What:     `val` is a binding that cannot be reassigned, like TypeScript's `const`. The text in quotes is a `String`.
// Why:      Google's copy of Maven Central is asked first: Maven Central has answered GitHub's and rented machines with
//           429 (Too Many Requests), and the copy served every file of the trials.
//
// In TS you'd write (pseudocode):
// ```ts
// const googleCopy = 'https://maven-central.storage-download.googleapis.com/maven2/';
// ```
val googleCopy = "https://maven-central.storage-download.googleapis.com/maven2/"
// The address Gradle's `mavenCentral()` stands for, asked second.
val mavenCentral = "https://repo.maven.apache.org/maven2/"

// What:     `System.getProperty(name)` reads a setting passed to the Java process as `-Dname=value`. Its answer may be
//           `null` (absent). `?.` calls `split` only when it is not, and `split(",")` cuts the text at each comma into a
//           `List<String>`.
// Why:      The tests put two stand-in repositories on this machine in place of the two sites. No build sets it.
//
// In TS you'd write (pseudocode):
// ```ts
// const standIns: string[] | undefined = systemProperties.get('monochromatic.librarySites')?.split(',');
// ```
val standIns = System.getProperty("monochromatic.librarySites")?.split(",")
// What:     `?:` gives the right side when the left is `null`, like TypeScript's `??`. `standIns?.get(0)` is the first
//           entry, or `null` without a list.
// Why:      The site asked first in this build.
//
// In TS you'd write (pseudocode):
// ```ts
// const firstSite = standIns?.[0] ?? googleCopy;
// ```
val firstSite = standIns?.get(0) ?: googleCopy
// The site asked second in this build.
val secondSite = standIns?.get(1) ?: mavenCentral
// What:     `listOf(a, b, c)` is a read-only `List<String>`; its sibling `mutableListOf` could be appended to.
// Why:      A download whose address starts with one of these is Maven Central's content and may come from either site.
//           `repo1.maven.org` is Maven Central's older name. Every other address passes through untouched.
//
// In TS you'd write (pseudocode):
// ```ts
// const switchedAddresses: readonly string[] = [firstSite, secondSite, 'https://repo1.maven.org/maven2/'];
// ```
val switchedAddresses = listOf(firstSite, secondSite, "https://repo1.maven.org/maven2/")

// What:     A number with a name. After this many refusals in a row the order of the two sites is turned round.
// Why:      A site that hangs costs Gradle's whole read timeout, 30 seconds, for every file asked of it first. Three is
//           how often Gradle itself tries a repository before giving it up.
//
// In TS you'd write (pseudocode):
// ```ts
// const refusalsBeforeTurningRound = 3;
// ```
val refusalsBeforeTurningRound = 3
// What:     `AtomicInteger()` calls the constructor (Kotlin writes no `new`) and starts the count at zero.
// Why:      How often in a row the first site has not served, counted across parallel downloads.
//
// In TS you'd write (pseudocode):
// ```ts
// let refusalsInARow = 0;
// ```
val refusalsInARow = AtomicInteger()
// What:     `Logging.getLogger(name)` returns a `Logger`. Its `lifecycle` level prints in every ordinary build.
// Why:      A switch has to show in the build's output, where the CI step reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// const log = getLogger('switch-library-sites');
// ```
val log = Logging.getLogger("switch-library-sites")
// The words every line of this file starts with. The push checks look for them.
val lead = "library sites:"

// What:     `fun name(parameter: Type): Result` declares a function. `Array<out Any?>` is an array whose entries are any
//           value or `null`: `Any?` is TypeScript's `unknown`, and `out` says this function only reads the array.
// Why:      Every call a stand-in receives and does not change goes on to Gradle's own object through this one place.
//
// In TS you'd write (pseudocode):
// ```ts
// function passOn(target: object, method: Function, args: readonly unknown[]): unknown
// ```
fun passOn(target: Any, method: Method, arguments: Array<out Any?>): Any? {
    // What:     `try { a } catch (e: Kind) { b }` is an expression in Kotlin, so `return try ...` returns what `a` or `b`
    //           yields. `method.invoke(target, ...)` calls the method by name; `*arguments` spreads the array into
    //           separate arguments, like `...args`. `targetException` is what was inside the envelope.
    // Why:      Gradle must see the error its own code threw, not the envelope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return method.apply(target, args);
    // ```
    return try {
        method.invoke(target, *arguments)
    } catch (envelope: InvocationTargetException) {
        throw envelope.targetException
    }
}

// What:     `(Method, Array<out Any?>) -> Any?` is a function type, like `(method, args) => unknown`. `Class<*>` is a
//           type as a value, whatever type it is (`*`).
// Why:      Both stand-ins below are made the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// function standInFor(face: Interface, answer: (method: Function, args: unknown[]) => unknown): object
// ```
fun standInFor(face: Class<*>, answer: (Method, Array<out Any?>) -> Any?): Any {
    // What:     `Proxy.newProxyInstance` takes a class loader (where Java looks types up), an array of the interfaces to
    //           claim and the handler. `InvocationHandler { _, method, arguments -> ... }` writes that one-method
    //           interface as a function; `_` is a parameter nobody reads (the proxy itself). A method without
    //           parameters passes `null` instead of an empty array, which `?:` replaces.
    // Why:      Gradle gets an object of the interface it expects, and this file sees every call on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Proxy({}, { get: (_, name) => (...args) => answer(name, args ?? []) });
    // ```
    return Proxy.newProxyInstance(
        face.classLoader,
        arrayOf(face),
        InvocationHandler { _, method, arguments -> answer(method, arguments ?: emptyArray<Any?>()) },
    )
}

// What:     `generateSequence(first) { next }` makes a lazy chain: `first`, then `next` of it, until `next` is `null`.
//           `it` names the one parameter of a short function. `.last()` walks to the end. A string template writes
//           values into text with `$name` or `${expression}`.
// Why:      The deepest cause says why a download was not served. Gradle's wrappers around it name the address, and the
//           push checks read such a line as a download that failed, so only the status or the cause is kept.
//
// In TS you'd write (pseudocode):
// ```ts
// function reasonOf(failure: Error): string {
//   let deepest = failure;
//   while (deepest.cause) deepest = deepest.cause;
//   return deepest.message.split('Received status code ').at(-1);
// }
// ```
fun reasonOf(failure: Throwable): String {
    val deepest = generateSequence(failure) { it.cause }.last()
    // What:     `deepest.message ?: "${deepest.javaClass.name}"` takes the error's text, or the name of its class when it
    //           has none. `substringAfter` gives what follows the words, or the whole text when they are not in it.
    // Why:      "429 from server: Too Many Requests" or "Read timed out" is what a reader needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (deepest.message ?? deepest.name).split('Received status code ').at(-1);
    // ```
    return (deepest.message ?: deepest.javaClass.name).substringAfter("Received status code ")
}

// What:     `this.javaClass` is the class Gradle made of this file, and its `classLoader` the place Java looks types up
//           from here. `Class.forName(name, false, loader)` finds a type by its name; `false` means "do not run its setup
//           yet". It throws when there is none. The loader of the build object itself does not see the transport types.
// Why:      Every internal type is found by name, so a Gradle that moved one makes the switch step aside instead of
//           breaking the build at compile time.
//
// In TS you'd write (pseudocode):
// ```ts
// const typeNamed = (name: string) => require(name);
// ```
fun typeNamed(name: String): Class<*> = Class.forName(name, false, this.javaClass.classLoader)

// What:     The function that does the work. It returns nothing (Kotlin's `Unit`, TypeScript's `void`).
// Why:      All the looking up happens here, once per build, so that one `try` around the call covers it.
//
// In TS you'd write (pseudocode):
// ```ts
// function switchLibrarySites(): void
// ```
fun switchLibrarySites() {
    // What:     `System.nanoTime()` is the JVM's monotonic clock in nanoseconds, like `performance.now()` in
    //           TypeScript but counted in nanoseconds. `1_500_000_000L` is one and a half seconds of those (the `L`
    //           suffix makes it a 64-bit whole number).
    // Why:      Planted processor cost for the speed test's red run: the loop below burns one and a half seconds before
    //           the switch is set up, so the build with this script takes far longer than the same build without it.
    // Gotcha:   `nanoTime` is not wall-clock time and wraps; subtracting two readings measures a distance, never a date.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plantedUntilNanoseconds = performance.now() * 1_000_000 + 1_500_000_000;
    // ```
    val plantedUntilNanoseconds = System.nanoTime() + 1_500_000_000L
    // What:     `while (condition) { }` repeats an empty body while the condition holds; the body is empty because the
    //           only work is letting processor time pass.
    // Why:      Burn processor time until the planted end, so the build with the script is over the speed test's bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (performance.now() < plantedUntilNanoseconds / 1_000_000) {}
    // ```
    while (System.nanoTime() < plantedUntilNanoseconds) {
    }
    // The package of the transport types: Gradle 9.9 moved the factory there from the older one below.
    val moved = "org.gradle.internal.resource.transport.RepositoryTransportFactory"
    // Gradle 9.8's name for the same factory.
    val older = "org.gradle.api.internal.artifacts.repositories.transport.RepositoryTransportFactory"
    // What:     `runCatching { ... }` runs the braces and returns a `Result` holding the value or the error;
    //           `getOrElse` takes the value or runs its own braces.
    // Why:      Whichever of the two names this Gradle has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let factoryType; try { factoryType = typeNamed(moved); } catch { factoryType = typeNamed(older); }
    // ```
    val factoryType = runCatching { typeNamed(moved) }.getOrElse { typeNamed(older) }
    // What:     `gradle.javaClass.getMethod("getServices").invoke(gradle)` calls a method by name, because the public
    //           `Gradle` type does not show it. It returns Gradle's registry of the objects a build is made of.
    // Why:      The transport factory of this build is one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const services = (gradle as any).getServices();
    // ```
    val services = gradle.javaClass.getMethod("getServices").invoke(gradle)
    // What:     Asks the registry for its one object of a type. `Class::class.java` is the type "a type as a value", which
    //           tells Java which `get` is meant.
    // Why:      This is the very factory every repository of this build gets its downloader from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const factory = services.get(factoryType);
    // ```
    val factory = typeNamed("org.gradle.internal.service.ServiceRegistry")
        .getMethod("get", Class::class.java)
        .invoke(services, factoryType)
    // What:     `getDeclaredField` finds a field by name, also a private one, and `isAccessible = true` lifts the privacy
    //           for this file. The statement after it reads the field.
    // Why:      The factory keeps its downloaders, one per kind of address, in a private list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = (factory as any).registeredProtocols;
    // ```
    val listField = factoryType.getDeclaredField("registeredProtocols").apply { isAccessible = true }
    // What:     `as MutableList<Any>` tells the compiler to treat the value as a list that can be changed, like a
    //           TypeScript cast. `@Suppress` silences the warning that the cast cannot be checked.
    // Why:      An entry of this very list is replaced below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const connectorFactories = listField.get(factory) as unknown[];
    // ```
    @Suppress("UNCHECKED_CAST")
    val connectorFactories = listField.get(factory) as MutableList<Any>

    // The kind of thing that makes downloaders for one kind of address.
    val connectorFactoryFace = typeNamed("org.gradle.internal.resource.connector.ResourceConnectorFactory")
    // The kind of thing that downloads.
    val connectorFace = typeNamed("org.gradle.internal.resource.transfer.ExternalResourceConnector")
    // Which kinds of address a factory serves.
    val protocolsOf = connectorFactoryFace.getMethod("getSupportedProtocols")
    // Which credentials a repository was declared with.
    val authenticationsOf = typeNamed("org.gradle.internal.resource.connector.ResourceConnectorSpecification")
        .getMethod("getAuthentications")
    // Gradle's name of one download, its address, and the way to make another.
    val nameType = typeNamed("org.gradle.internal.resource.ExternalResourceName")
    // What:     `getMethod("getUri")` is the method that answers with the address.
    // Why:      Read for every download.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uriOf = (name) => name.getUri();
    // ```
    val uriOf = nameType.getMethod("getUri")
    // What:     `getConstructor(URI::class.java)` is the constructor taking one address.
    // Why:      A switched download needs a name pointing at the other site.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nameFor = (uri: URL) => new ExternalResourceName(uri);
    // ```
    val nameFor = nameType.getConstructor(URI::class.java)

    // What:     A function declared inside a function, which sees the values around it.
    // Why:      One download of Maven Central content: ask the two sites in turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function fetchFromEitherSite(connector, method, args, path: string): unknown
    // ```
    fun fetchFromEitherSite(connector: Any, method: Method, arguments: Array<out Any?>, path: String): Any? {
        // What:     `if (...) a else b` is an expression in Kotlin, like TypeScript's `cond ? a : b`. `get()` reads the
        //           shared count.
        // Why:      The first site goes first until it has refused too often in a row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sites = refusalsInARow < limit ? [firstSite, secondSite] : [secondSite, firstSite];
        // ```
        val sites = if (refusalsInARow.get() < refusalsBeforeTurningRound) {
            listOf(firstSite, secondSite)
        } else {
            listOf(secondSite, firstSite)
        }
        // What:     `mutableListOf<Pair<String, Exception>>()` is an empty list that can be appended to; each entry is a
        //           `Pair`, a two-value record.
        // Why:      What each site that did not serve answered, for the message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refusals: [site: string, failure: Error][] = [];
        // ```
        val refusals = mutableListOf<Pair<String, Exception>>()
        // What:     `for (site in sites)` walks the list, like `for (const site of sites)`.
        // Why:      The second site is asked only when the first did not serve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const site of sites) {
        // ```
        for (site in sites) {
            // What:     `copyOf()` copies the array; the entry at 0 is then replaced. `newInstance` calls the constructor.
            // Why:      The same request with the same address under this site.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const switched = [new ExternalResourceName(new URL(site + path)), ...args.slice(1)];
            // ```
            val switched: Array<Any?> = arrayOf(*arguments)
            switched[0] = nameFor.newInstance(URI(site + path))
            try {
                // What:     `null` from Gradle's downloader means the site answered "not there" (404).
                // Why:      A file that arrived ends the loop; a missing one sends the question to the other site.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answer = passOn(connector, method, switched);
                // ```
                val answer = passOn(connector, method, switched)
                if (answer != null) {
                    // What:     `updateAndGet { ... }` changes the shared number in one step; `it` is its old value.
                    // Why:      The first site serving again ends a run of refusals, unless the order is already turned.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (site === firstSite && refusalsInARow < limit) refusalsInARow = 0;
                    // ```
                    if (site == firstSite) {
                        refusalsInARow.updateAndGet { if (it < refusalsBeforeTurningRound) 0 else it }
                    }
                    // What:     `for ((refusedBy, failure) in refusals)` takes each pair apart, like
                    //           `for (const [refusedBy, failure] of refusals)`.
                    // Why:      A download another site refused and this one served is told, and is no failure.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (const [refusedBy, failure] of refusals) log.lifecycle(...);
                    // ```
                    for ((refusedBy, failure) in refusals) {
                        log.lifecycle("$lead $refusedBy did not serve $path (${reasonOf(failure)}); $site served it")
                    }
                    return answer
                }
            } catch (failure: Exception) {
                // What:     `refusals.add(site to failure)` appends the pair; `a to b` writes a `Pair`.
                // Why:      Any error of a site, a refused status, a closed connection or silence, sends the question on.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // refusals.push([site, failure]);
                // ```
                refusals.add(site to failure)
                // What:     `incrementAndGet()` adds one and returns the new value, in one step.
                // Why:      The turn of the order is told once, by the download that reaches the limit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (site === firstSite && ++refusalsInARow === limit) log.lifecycle(...);
                // ```
                if (site == firstSite && refusalsInARow.incrementAndGet() == refusalsBeforeTurningRound) {
                    log.lifecycle(
                        "$lead $firstSite did not serve $refusalsBeforeTurningRound times in a row " +
                            "(${reasonOf(failure)}); asking $secondSite first for the rest of this build",
                    )
                }
            }
        }
        // What:     `joinToString` writes each entry with the given function and joins them with the separator.
        // Why:      Both sites by name, with what each answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answers = sites.map((site) => ...).join('; ');
        // ```
        val answers = sites.joinToString("; ") { site ->
            // What:     `firstOrNull { ... }` finds the first entry that matches, or `null`. `it.first` is the pair's first
            //           value. `?.let { ... }` runs the braces only on a found entry.
            // Why:      A site without a recorded refusal answered "not there".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const refusal = refusals.find(([refusedBy]) => refusedBy === site);
            // return refusal ? `${site} did not serve it (${reasonOf(refusal[1])})` : `${site} does not have it`;
            // ```
            refusals.firstOrNull { it.first == site }?.let { "$site did not serve it (${reasonOf(it.second)})" }
                ?: "$site does not have it"
        }
        // What:     `isNotEmpty()` is true for a list with something in it.
        // Why:      A refusal that no site made good is told apart: the push checks read "not served" as a refused
        //           download. Gradle's own message can hide it, as it does when it looks for a plugin. A file neither
        //           site has is told only for a library's `.pom`, so a missing library names both sites and a probe for
        //           an optional file stays quiet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (refusals.length > 0) log.lifecycle(...); else if (path.endsWith('.pom')) log.lifecycle(...);
        // ```
        if (refusals.isNotEmpty()) {
            log.lifecycle("$lead not served: $path: $answers")
        } else if (path.endsWith(".pom")) {
            log.lifecycle("$lead neither site has $path: $answers")
        }
        // What:     `path.endsWith(...)` asks how the text ends; `||` means "or".
        // Why:      These three kinds of file say whether a library exists and what it needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const describesALibrary = ['.pom', '.module', 'maven-metadata.xml'].some((end) => path.endsWith(end));
        // ```
        val describesALibrary = path.endsWith(".pom") || path.endsWith(".module") || path.endsWith("maven-metadata.xml")
        // What:     `none { ... }` is true when no entry matches; `it.first` is the pair's first value, the site. `&&`
        //           means "and", `!` "not".
        // Why:      Maven Central is where the files come from, and its copy may lag behind. So Maven Central saying "not
        //           there" settles it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const originRefused = refusals.some(([refusedBy]) => refusedBy === secondSite);
        // ```
        val originRefused = !refusals.none { it.first == secondSite }
        // What:     `size` is the length of a list. `return null` is Gradle's own "not there".
        // Why:      "Not there" is the answer when a site said so and either Maven Central was the one, or the file
        //           describes no library. When only the copy said so about a library's description and Maven Central
        //           refused, nobody knows whether it exists, and Gradle would go on without it and remember that. A file
        //           that describes nothing is often asked only to see whether there is one, as the `.jar` beside a
        //           plugin's description, and failing on that would break a build that needs nothing. On "not there"
        //           Gradle goes on to the next repository the build declares, or says the library was not found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (refusals.length < sites.length && (!originRefused || !describesALibrary)) return undefined;
        // ```
        if (refusals.size < sites.size && (!originRefused || !describesALibrary)) {
            return null
        }
        // What:     `throw ResourceException(message, cause)` raises Gradle's public error for a download, keeping the
        //           first refusal as its cause. `.first()` is the list's first entry, `.second` the pair's second value.
        // Why:      Gradle reads the cause to decide whether to try again. It prints the message of this kind of error
        //           among the causes of a failed build, and leaves out the message of a plain `GradleException`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`Neither library site served ${path}: ${answers}`, { cause: refusals[0][1] });
        // ```
        throw org.gradle.api.resources.ResourceException(
            "No library site served $path: $answers",
            refusals.first().second,
        )
    }

    // What:     `String?` is "a text or nothing". `generateSequence` walks the error and its causes; `mapNotNull` keeps the
    //           messages there are; `substringAfter(quote, "")` and `substringBefore(quote)` cut out what stands between
    //           the first two single quotes; `firstNotNullOfOrNull` gives the first answer that is not nothing.
    // Why:      The Gradle plugin portal answers a file it does not hold itself by sending Gradle on to Maven Central.
    //           When Maven Central then refuses, Gradle's error names the address it was sent to, and only there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pathBehindRedirect(failure: Error): string | undefined {
    //   for (let cause = failure; cause; cause = cause.cause) {
    //     const named = cause.message.split("'")[1] ?? '';
    //     const base = switchedAddresses.find((start) => named.startsWith(start));
    //     if (base) return named.slice(base.length);
    //   }
    // }
    // ```
    fun pathBehindRedirect(failure: Throwable): String? =
        generateSequence(failure) { it.cause }
            .mapNotNull { it.message }
            .map { it.substringAfter("'", "").substringBefore("'") }
            .firstNotNullOfOrNull { named ->
                switchedAddresses.firstOrNull { named.startsWith(it) }?.let { named.substring(it.length) }
            }

    // What:     A download from any other address, passed on to Gradle's own downloader. `?: throw failure` raises the
    //           first error again when what stands left of it is nothing: here when the error names no address of Maven
    //           Central.
    // Why:      A refusal that came from Maven Central behind a redirect is made good by the two library sites, and their
    //           answer is the answer, "not there" too: raising the refusal again would make Gradle give up the whole
    //           repository. Any other error of that repository stays as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function fetchFollowingRedirects(connector, method, args, address: string): unknown
    // ```
    fun fetchFollowingRedirects(connector: Any, method: Method, arguments: Array<out Any?>, address: String): Any? {
        // What:     `return try { a } catch (e: Exception) { b }` returns what `a` yields, or what `b` yields when `a`
        //           threw.
        // Why:      The ordinary road first; the two sites only when it failed on Maven Central.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return passOn(connector, method, args); } catch (failure) { ... }
        // ```
        return try {
            passOn(connector, method, arguments)
        } catch (failure: Exception) {
            val path = pathBehindRedirect(failure) ?: throw failure
            log.lifecycle("$lead $address led to Maven Central, which did not serve $path; asking the library sites")
            fetchFromEitherSite(connector, method, arguments, path)
        }
    }

    // What:     The stand-in for one downloader. `method.name in setOf(...)` asks whether the set holds the name, and
    //           `isInstance` whether a value is of a type. `firstOrNull()` is the first argument, or `null` without one.
    // Why:      Asking for a file (`withContent`) and asking about one (`getMetaData`) name a download as their first
    //           argument. Listing and uploading pass through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const switchingConnector = (connector) => standInFor(connectorFace, (method, args) => {
    // ```
    fun switching(connector: Any): Any = standInFor(connectorFace) { method, arguments ->
        val name = arguments.firstOrNull()
        val asks = method.name in setOf("withContent", "getMetaData") && nameType.isInstance(name)
        // What:     `when { condition -> value }` as the last expression of the braces is what the braces return: the
        //           first branch whose condition holds, like an `if` / `else if` chain. `firstOrNull` as above.
        // Why:      Maven Central's content has a second site; another address has one when it sends Gradle there; a
        //           listing or an upload passes through.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = asks ? String(uriOf(name)) : '';
        // const base = switchedAddresses.find((start) => address.startsWith(start));
        // ```
        val address = if (asks) uriOf.invoke(name).toString() else ""
        val base = switchedAddresses.firstOrNull { address.startsWith(it) }
        when {
            !asks -> passOn(connector, method, arguments)
            base == null -> fetchFollowingRedirects(connector, method, arguments, address)
            else -> fetchFromEitherSite(connector, method, arguments, address.substring(base.length))
        }
    }

    // The words a stand-in factory answers `toString` with, so that a second copy of this file does not wrap it again.
    val marker = "switch-library-sites stand-in"
    // What:     `indices` is the range of valid positions of the list.
    // Why:      Entries are replaced in place, so the walk is by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let position = 0; position < connectorFactories.length; position++) {
    // ```
    for (position in connectorFactories.indices) {
        val original = connectorFactories[position]
        // What:     `as Set<*>` reads the answer as a set of anything; `in` asks for membership.
        // Why:      Only the downloader for web addresses has two sites to switch between.
        //           An init script and a settings file of one build may both hold this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!protocolsOf(original).has('https') || String(original) === marker) continue;
        // ```
        if ("https" !in (protocolsOf.invoke(original) as Set<*>) || original.toString() == marker) {
            continue
        }
        // What:     Writes a stand-in over the entry. `when { condition -> value }` picks the first branch whose condition
        //           holds, like an `if` / `else if` chain.
        // Why:      Every downloader this factory makes from now on is a switching one, except for a repository
        //           declared with credentials, which must not be sent to another host.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // connectorFactories[position] = standInFor(connectorFactoryFace, (method, args) => { ... });
        // ```
        connectorFactories[position] = standInFor(connectorFactoryFace) { method, arguments ->
            // What:     `!!` says "this is not `null`" and throws if it is, like TypeScript's `!` but checked.
            //           `Collection<*>` is a list or set of anything.
            // Why:      Gradle's factory always returns a downloader; the stand-in goes around that one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (method === 'createResourceConnector' && authenticationsOf(args[0]).size === 0) {
            // ```
            when {
                method.name == "toString" -> marker
                method.name == "createResourceConnector" &&
                    (authenticationsOf.invoke(arguments[0]) as Collection<*>).isEmpty() -> {
                    switching(passOn(original, method, arguments)!!)
                }
                else -> passOn(original, method, arguments)
            }
        }
    }
}

// What:     Calls the function, and catches every `Exception` of the looking up.
// Why:      A Gradle built otherwise than this file expects must still build, as it did without this file.
//
// In TS you'd write (pseudocode):
// ```ts
// try { switchLibrarySites(); } catch (problem) { log.warn(...); }
// ```
try {
    switchLibrarySites()
} catch (problem: Exception) {
    log.warn(
        "$lead switching is off: Gradle ${gradle.gradleVersion} is not built the way this file expects ($problem). " +
            "Downloads go to the repositories the build declares.",
    )
}
