/* The file upstream LibreDWG's configure generates from src/version.c.in --
   the only one that depends on the package version -- for the build that
   does not run configure (see config.h beside it). It is GPL-3.0-or-later
   like the rest of the vendored library. */

#include "config.h"
#include "dwg.h"

EXPORT const char *
dwg_api_version_string (void)
{
  return PACKAGE_VERSION;
}

EXPORT const char *
dwg_api_package_string (void)
{
  return PACKAGE_STRING;
}
