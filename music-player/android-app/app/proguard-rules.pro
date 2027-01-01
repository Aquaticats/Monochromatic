# R8 rules for the release build (isMinifyEnabled in build.gradle.kts).
#
# The JVM looks up the engine and heading entry points by their mangled native names.
-keepclasseswithmembers,includedescriptorclasses class dev.monochromatic.musicplayer.NativeBridge {
    native <methods>;
}

# The template snapshot object is filled by field name from Rust through JNI.
-keep class dev.monochromatic.musicplayer.core.TemplateSnapshot { *; }

# The text solver calls back synchronously into Compose for glyph measurements and the final lines.
-keepclassmembers class dev.monochromatic.musicplayer.HeadingMetrics {
    long ink(int, java.lang.String, float);
    float[] advances(int, java.lang.String);
    void place(int, java.lang.String, int, int, int, float);
}

# The cache actor asks this loader for the cache's secret in the keystore, and has it stored there.
# Without this rule R8 removed all three, since only Rust calls them, and no release ever reached the keystore.
-keepclassmembers class dev.monochromatic.musicplayer.PeakKeystoreLoader {
    int loadQuietly();
    byte[] takeSecret();
    boolean sealSecret(byte[]);
}

# The cache actor asks this opener for a detached descriptor while trying Opus locks.
-keepclassmembers class dev.monochromatic.musicplayer.PeakCacheFileOpener {
    int openFd(java.lang.String);
}

# UniFFI JNI backend: the JVM binds `external fun`s by their mangled names,
# and the Rust scaffolding calls the generated lift functions by class, name and descriptor.
# Keep each generated `Scaffolding` object and its `native` methods, plus classes in
# their descriptors, so R8 neither removes nor renames the `Java_...` bindings.
-keepclasseswithmembers,includedescriptorclasses class uniffi.**, dev.monochromatic.musicplayer.search.**, dev.monochromatic.musicplayer.facts.**, dev.monochromatic.musicplayer.theme.**, dev.monochromatic.musicplayer.rail.**, dev.monochromatic.musicplayer.notices.**, dev.monochromatic.musicplayer.queue.** { native <methods>; }

# Keep the shared `uniffi.UniffiKt` class and its public static functions, because Rust
# resolves `uniffi/uniffiContinuationResume` by class, name and descriptor.
-keep class uniffi.UniffiKt { public static *; }

# Keep the search package's `UniffiKt` class and its public static lift functions, because Rust
# resolves `dev/monochromatic/musicplayer/search/uniffi/UniffiKt.liftType20` and the other
# generated lifts by class, name and descriptor.
-keep class dev.monochromatic.musicplayer.search.uniffi.UniffiKt { public static *; }

# Keep the file-facts package's generated lift functions, because Rust resolves
# `dev/monochromatic/musicplayer/facts/uniffi/UniffiKt.liftType*` by class, name and descriptor.
-keep class dev.monochromatic.musicplayer.facts.uniffi.UniffiKt { public static *; }

# Keep the theme-roles package's generated lift functions, because Rust resolves
# `dev/monochromatic/musicplayer/theme/uniffi/UniffiKt.liftType*` by class, name and descriptor.
-keep class dev.monochromatic.musicplayer.theme.uniffi.UniffiKt { public static *; }

# Keep the folder-rail package's generated lift functions, because Rust resolves
# `dev/monochromatic/musicplayer/rail/uniffi/UniffiKt.liftType*` by class, name and descriptor.
-keep class dev.monochromatic.musicplayer.rail.uniffi.UniffiKt { public static *; }

# Keep the license-notice-blocks package's generated lift functions, because Rust resolves
# `dev/monochromatic/musicplayer/notices/uniffi/UniffiKt.liftType*` by class, name and descriptor.
-keep class dev.monochromatic.musicplayer.notices.uniffi.UniffiKt { public static *; }

# Keep the generated search classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.search.** { *; }

# Keep the generated file-facts classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.facts.** { *; }

# Keep the generated theme-roles classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.theme.** { *; }

# Keep the play-queue package's generated lift functions, because Rust resolves
# `dev/monochromatic/musicplayer/queue/uniffi/UniffiKt.liftType*` by class and name.
-keep class dev.monochromatic.musicplayer.queue.uniffi.UniffiKt { public static *; }

# Keep the generated play-queue classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.queue.** { *; }

# Keep the playback-session package's generated lift functions, because Rust resolves
# `dev/monochromatic/musicplayer/session/uniffi/UniffiKt.liftType*` by class and name.
-keep class dev.monochromatic.musicplayer.session.uniffi.UniffiKt { public static *; }

# Keep the generated playback-session classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.session.** { *; }

# Keep the generated folder-rail classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.rail.** { *; }

# Keep the generated license-notice-blocks classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.notices.** { *; }

# Keep the generated shared runtime classes, members and names that every UniFFI package uses,
# including scaffolding initialization and handle cleanup.
-keep class uniffi.** { *; }

# The music-folder cache bridge calls these Kotlin methods and reads these result fields only from Rust.
-keepclassmembers class dev.monochromatic.musicplayer.MusicFolderCache {
    long openRead(java.lang.String);
    long openAppend(java.lang.String);
    dev.monochromatic.musicplayer.MusicFolderListResult list();
    long createFile(java.lang.String);
    int renameFile(java.lang.String, java.lang.String);
    int deleteFile(java.lang.String);
    dev.monochromatic.musicplayer.MusicFolderBytesResult readNote(java.lang.String);
    int writeNote(java.lang.String, byte[]);
    int deleteNote(java.lang.String);
    dev.monochromatic.musicplayer.MusicFolderLongResult writerNumber();
    dev.monochromatic.musicplayer.MusicFolderLongResult takeNewWriterNumber();
    java.lang.String folderKey();
    java.lang.String openedPrefix();
    java.lang.String openedPathOfTrackUri(java.lang.String);
    java.lang.Throwable takeCaughtFailure();
}
-keep class dev.monochromatic.musicplayer.MusicFolderListResult { *; }
-keep class dev.monochromatic.musicplayer.MusicFolderBytesResult { *; }
-keep class dev.monochromatic.musicplayer.MusicFolderLongResult { *; }
-keep class dev.monochromatic.musicplayer.MusicFolderEventResult { *; }
