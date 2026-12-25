/*
 * The smallest window a GTK 4 program can show, to time the repository's GTK programs against:
 * an application that opens one window with nothing in it.
 * smallest_windows.rs builds it with the runner's C compiler at test time.
 */
/* What:     #include pastes a library's declarations in; gtk/gtk.h is all of GTK.
   Why:      The application and its window are GTK's.
   In TS you'd write (pseudocode):
   ```ts
   import * as Gtk from 'gtk4';
   ``` */
#include <gtk/gtk.h>

/* What:     A function GTK calls when the application starts. `static` keeps it inside this file.
             `GtkApplication *app` is a pointer, the address of the application; `gpointer data` is unused.
   Why:      GTK opens windows from this signal.
   In TS you'd write (pseudocode):
   ```ts
   function showWindow(app: Gtk.Application): void
   ``` */
static void show_window(GtkApplication *app, gpointer data) {
  /* What:     Makes a window that belongs to the application and asks for it on screen.
               `GTK_WINDOW(window)` views the widget as a window.
     Why:      This window is what is timed.
     In TS you'd write (pseudocode):
     ```ts
     new Gtk.ApplicationWindow({ application: app }).present();
     ``` */
  GtkWidget *window = gtk_application_window_new(app);
  gtk_window_present(GTK_WINDOW(window));
  /* What:     `(void)data` says the parameter is left unused on purpose.
     Why:      The compiler would warn about it. */
  (void)data;
}

/* What:     Where the program starts: `argc` and `argv` are its arguments.
             Returns its exit status.
   Why:      A GTK application runs its loop until its last window closes.
   In TS you'd write (pseudocode):
   ```ts
   const app = new Gtk.Application({ applicationId: 'dev.monochromatic.SmallestWindow' });
   app.on('activate', showWindow);
   process.exitCode = app.run(process.argv);
   ``` */
int main(int argc, char **argv) {
  /* A new application, registered on the session bus under its name as the timed programs are. */
  GtkApplication *app = gtk_application_new("dev.monochromatic.SmallestWindow", G_APPLICATION_DEFAULT_FLAGS);
  /* What:     `g_signal_connect` adds a listener; `G_CALLBACK` casts the function to GTK's listener type,
               and `NULL` is the data handed to it, none.
     Why:      The window is opened when the application starts. */
  g_signal_connect(app, "activate", G_CALLBACK(show_window), NULL);
  /* Runs the application until its window closes, and ends with its status. */
  return g_application_run(G_APPLICATION(app), argc, argv);
}
