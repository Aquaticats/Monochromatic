/* Reads a file the way iwd reads a stored network file, and prints the Passphrase it finds, in hex, so
   the run can compare bytes without printing the value.
   ell 0.83, ell/settings.c: l_settings_load_from_file then l_settings_get_string. */
#include <stdint.h>
#include <stdio.h>

#include <ell/settings.h>
#include <ell/util.h>

int main(int argc, char **argv)
{
	struct l_settings *settings;
	char *value;
	const unsigned char *c;

	if (argc != 2)
		return 64;

	settings = l_settings_new();
	if (!l_settings_load_from_file(settings, argv[1])) {
		printf("LOAD-FAILED\n");
		return 0;
	}

	value = l_settings_get_string(settings, "Security", "Passphrase");
	if (!value) {
		printf("NO-VALUE\n");
		return 0;
	}

	for (c = (const unsigned char *) value; *c; c++)
		printf("%02x", *c);
	printf("\n");

	l_free(value);
	l_settings_free(settings);
	return 0;
}
