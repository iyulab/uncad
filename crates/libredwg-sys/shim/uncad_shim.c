#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "dwg.h"
#include "dwg_api.h"
/* Private LibreDWG headers (vendor/libredwg/src, on the include path in
   build.rs): bits.h for Bit_Chain; decode.h for
   dwg_decode; logging.h for the `loglevel` global the file-based reader
   sets from dwg->opts. */
#include "bits.h"
#include "decode.h"
#include "logging.h"
#include "uncad_shim.h"

void *
uncad_object_entity_ptr (Dwg_Object *obj)
{
  /* dwg_object_to_entity() dereferences obj->supertype with no null check
     of its own -- every current Rust call site already null-checks obj
     before calling this, but this shim's own contract shouldn't rely on
     callers upholding that silently; fail closed instead of crashing. */
  if (!obj)
    return NULL;
  int error = 0;
  Dwg_Object_Entity *ent = dwg_object_to_entity (obj, &error);
  if (!ent || error)
    return NULL;
  return (void *)ent->tio.UNKNOWN_ENT;
}

void *
uncad_object_object_ptr (Dwg_Object *obj)
{
  /* Same reasoning as uncad_object_entity_ptr above. */
  if (!obj)
    return NULL;
  int error = 0;
  Dwg_Object_Object *o = dwg_object_to_object (obj, &error);
  if (!o || error)
    return NULL;
  return (void *)o->tio.UNKNOWN_OBJ;
}

/* --- reading from memory ------------------------------------------------ */

/* Copy of the file-static dwg_fixup_viewport_ids() in src/dwg.c, which
   dwg_read_file() runs after a successful decode and which this shim's
   memory-based reader must therefore run too: it gives every paper-space
   VIEWPORT its on_off/id the way AutoCAD numbers them, with the layout's
   own overall viewport (entmode 0) as id 0 / off. */
static void
fixup_viewport_ids (Dwg_Data *restrict dwg)
{
  BITCODE_BL i;
  BITCODE_RS last_id = 0;
  for (i = 0; i < dwg->num_objects; i++)
    {
      Dwg_Object *obj = &dwg->object[i];
      if (obj->supertype == DWG_SUPERTYPE_ENTITY
          && obj->fixedtype == DWG_TYPE_VIEWPORT)
        {
          Dwg_Entity_VIEWPORT *_obj = obj->tio.entity->tio.VIEWPORT;
          if (obj->tio.entity->entmode == 0)
            {
              _obj->on_off = 0;
              _obj->id = 0;
              last_id = 0;
            }
          else
            {
              _obj->on_off = 1;
              last_id++;
              _obj->id = last_id;
            }
        }
    }
}

int
uncad_dwg_read_bytes (const unsigned char *buf, size_t len, Dwg_Data *dwg)
{
  Bit_Chain dat;
  int error;
  unsigned int opts;

  if (!dwg)
    return DWG_ERR_INVALIDDWG;
  /* Same reset as dwg_read_file(): everything but the log-level bits. */
  opts = dwg->opts & DWG_OPTS_LOGLEVEL;
  loglevel = opts;
  memset (dwg, 0, sizeof (Dwg_Data));
  dwg->opts = opts;

  if (!buf || len < 6)
    return DWG_ERR_INVALIDDWG;

  /* dat_read_file() leaves the chain NUL-terminated (size + 1 bytes); a
     little extra zeroed slack costs nothing and protects the bit reader's
     look-ahead on a truncated file. */
  memset (&dat, 0, sizeof (Bit_Chain));
  dat.chain = (unsigned char *)calloc (1, len + 16);
  if (!dat.chain)
    return DWG_ERR_OUTOFMEM;
  memcpy (dat.chain, buf, len);
  dat.size = len;
  dat.opts = dwg->opts;

  error = dwg_decode (&dat, dwg);
  free (dat.chain);
  if (error >= DWG_ERR_CRITICAL)
    return error;

  fixup_viewport_ids (dwg);
  return error;
}

/* --- file header ---------------------------------------------------------- */

int
uncad_dwg_version (const Dwg_Data *dwg)
{
  return dwg ? (int)dwg->header.version : 0;
}

int
uncad_dwg_from_version (const Dwg_Data *dwg)
{
  return dwg ? (int)dwg->header.from_version : 0;
}

Dwg_Object_Ref *
uncad_dwg_ltype_continuous (const Dwg_Data *dwg)
{
  return dwg ? dwg->header_vars.LTYPE_CONTINUOUS : NULL;
}

uint16_t
uncad_dwg_numheader_vars (const Dwg_Data *dwg)
{
  return dwg ? (uint16_t)dwg->header.numheader_vars : 0;
}

int
uncad_dwg_template_read (const Dwg_Data *dwg)
{
  /* template.spec reads `description` first, and bit_read_T16/TU16 allocate
     it for every length, zero included: non-NULL exactly when the decoder
     found and read the section. The DXF importer copies $MEASUREMENT into
     the Template without it. */
  return (dwg && dwg->Template.description) ? 1 : 0;
}

/* --- MULTILEADER ------------------------------------------------------------ */

unsigned int
uncad_multileader_get_lines (void *entity, uncad_multileader_line_t **out_lines)
{
  *out_lines = NULL;
  if (!entity)
    return 0;
  Dwg_Entity_MULTILEADER *mleader = (Dwg_Entity_MULTILEADER *)entity;
  Dwg_MLEADER_AnnotContext *ctx = &mleader->ctx;

  /* First pass: count the lines with at least one point, across every
   * leader node, so out_lines can be sized exactly. A line's `type` is not
   * a filter: it is stored from R2010 only (earlier it reads 0, which would
   * drop every line of an older drawing), and "invisible" describes how the
   * line is drawn, not whether the file states it. */
  unsigned int total_lines = 0;
  for (BITCODE_BL i = 0; i < ctx->num_leaders; i++)
    {
      Dwg_LEADER_Node *node = &ctx->leaders[i];
      for (BITCODE_BL j = 0; j < node->num_lines; j++)
        {
          Dwg_LEADER_Line *line = &node->lines[j];
          if (line->num_points > 0 && line->points)
            total_lines++;
        }
    }
  if (total_lines == 0)
    return 0;

  uncad_multileader_line_t *lines
      = calloc (total_lines, sizeof (uncad_multileader_line_t));
  if (!lines)
    return 0;

  unsigned int k = 0;
  for (BITCODE_BL i = 0; i < ctx->num_leaders; i++)
    {
      Dwg_LEADER_Node *node = &ctx->leaders[i];
      for (BITCODE_BL j = 0; j < node->num_lines; j++)
        {
          Dwg_LEADER_Line *line = &node->lines[j];
          if (line->num_points == 0 || !line->points)
            continue;
          double *pts = malloc (sizeof (double) * 3 * line->num_points);
          if (!pts)
            continue;
          for (BITCODE_BL p = 0; p < line->num_points; p++)
            {
              pts[p * 3 + 0] = line->points[p].x;
              pts[p * 3 + 1] = line->points[p].y;
              pts[p * 3 + 2] = line->points[p].z;
            }
          lines[k].root = i;
          lines[k].num_points = line->num_points;
          lines[k].points = pts;
          lines[k].type = line->type;
          lines[k].arrow_size = line->arrow_size;
          lines[k].flags = line->flags;
          k++;
        }
    }

  *out_lines = lines;
  return k;
}

void
uncad_multileader_free_lines (uncad_multileader_line_t *lines, unsigned int num_lines)
{
  if (!lines)
    return;
  for (unsigned int i = 0; i < num_lines; i++)
    free (lines[i].points);
  free (lines);
}

unsigned int
uncad_multileader_get_roots (void *entity, uncad_multileader_root_t **out_roots)
{
  *out_roots = NULL;
  if (!entity)
    return 0;
  Dwg_Entity_MULTILEADER *mleader = (Dwg_Entity_MULTILEADER *)entity;
  Dwg_MLEADER_AnnotContext *ctx = &mleader->ctx;
  if (ctx->num_leaders == 0 || !ctx->leaders)
    return 0;
  uncad_multileader_root_t *roots
      = calloc (ctx->num_leaders, sizeof (uncad_multileader_root_t));
  if (!roots)
    return 0;
  for (BITCODE_BL i = 0; i < ctx->num_leaders; i++)
    {
      Dwg_LEADER_Node *node = &ctx->leaders[i];
      roots[i].has_last_point = node->has_lastleaderlinepoint ? 1 : 0;
      roots[i].last_point[0] = node->lastleaderlinepoint.x;
      roots[i].last_point[1] = node->lastleaderlinepoint.y;
      roots[i].last_point[2] = node->lastleaderlinepoint.z;
      roots[i].has_dogleg = node->has_dogleg ? 1 : 0;
      roots[i].dogleg_vector[0] = node->dogleg_vector.x;
      roots[i].dogleg_vector[1] = node->dogleg_vector.y;
      roots[i].dogleg_vector[2] = node->dogleg_vector.z;
      roots[i].dogleg_length = node->dogleg_length;
    }
  *out_roots = roots;
  return ctx->num_leaders;
}

void
uncad_multileader_free_roots (uncad_multileader_root_t *roots)
{
  free (roots);
}

void
uncad_multileader_get_content (void *entity, uncad_multileader_content_t *out)
{
  memset (out, 0, sizeof (*out));
  if (!entity)
    return;
  Dwg_Entity_MULTILEADER *mleader = (Dwg_Entity_MULTILEADER *)entity;
  Dwg_MLEADER_AnnotContext *ctx = &mleader->ctx;
  out->scale = ctx->scale_factor;
  out->text_height = ctx->text_height;
  out->arrow_size = ctx->arrow_size;
  if (ctx->has_content_txt)
    {
      Dwg_MLEADER_Content_MText *t = &ctx->content.txt;
      out->kind = 1;
      out->text = t->default_text;
      out->style = t->style;
      out->normal[0] = t->normal.x;
      out->normal[1] = t->normal.y;
      out->normal[2] = t->normal.z;
      out->location[0] = t->location.x;
      out->location[1] = t->location.y;
      out->location[2] = t->location.z;
      out->direction[0] = t->direction.x;
      out->direction[1] = t->direction.y;
      out->direction[2] = t->direction.z;
      out->rotation = t->rotation;
      out->width = t->width;
      out->line_spacing_factor = t->line_spacing_factor;
      out->alignment = t->alignment;
    }
  else if (ctx->has_content_blk)
    {
      Dwg_MLEADER_Content_Block *b = &ctx->content.blk;
      out->kind = 2;
      out->block = b->block_table;
      out->normal[0] = b->normal.x;
      out->normal[1] = b->normal.y;
      out->normal[2] = b->normal.z;
      out->location[0] = b->location.x;
      out->location[1] = b->location.y;
      out->location[2] = b->location.z;
      out->rotation = b->rotation;
      out->block_scale[0] = b->scale.x;
      out->block_scale[1] = b->scale.y;
      out->block_scale[2] = b->scale.z;
    }
}

/* --- names, version bands and codepage ---------------------------- */

const Dwg_String *
uncad_handle_name (const Dwg_Data *dwg, Dwg_Object_Ref *hdl)
{
  if (!dwg || !hdl)
    return NULL;
  /* As the library's dwg_dynapi_handle_name, without its UTF-8 conversion. */
  Dwg_Object *obj = dwg_ref_object_silent ((Dwg_Data *)dwg, hdl);
  if (!obj || !obj->name || !obj->tio.object)
    return NULL;
  const Dwg_DYNAPI_field *f = dwg_dynapi_entity_field (obj->name, "name");
  if (!f || !f->is_string)
    return NULL;
  const char *base = (const char *)obj->tio.object->tio.STYLE; /* any type */
  return *(const Dwg_String *const *)(const void *)(base + f->offset);
}

int
uncad_table_entry_name (Dwg_Data *dwg, const char *table, Dwg_Object_Ref *handle,
                        const Dwg_String **out_name, const char **out_literal)
{
  *out_name = NULL;
  *out_literal = NULL;
  if (!dwg || !table || !handle)
    return 0;
  /* As the library's dwg_handle_name, without its UTF-8 conversion. */
  if (!handle->absolute_ref && dwg->header.from_version > R_11)
    return 0;
  if (dwg->header.from_version <= R_12 && strcmp (table, "LTYPE") == 0)
    {
      if (handle->r11_idx == 32767)
        {
          *out_literal = "BYLAYER";
          return 1;
        }
      if (handle->r11_idx == 32766)
        {
          *out_literal = "BYBLOCK";
          return 1;
        }
    }
  Dwg_Object_Ref *ctrl = dwg_ctrl_table (dwg, table);
  if (!ctrl)
    return 0;
  Dwg_Object *cobj = dwg_resolve_handle (dwg, ctrl->absolute_ref);
  if (!cobj || !dwg_obj_is_control (cobj))
    return 0;
  void *_obj = cobj->tio.object->tio.APPID_CONTROL; /* any control type */
  BITCODE_BS num_entries = 0;
  Dwg_Object_Ref **hdlv = NULL;
  if (!dwg_dynapi_entity_value (_obj, cobj->name, "num_entries", &num_entries, NULL)
      || !num_entries
      || !dwg_dynapi_entity_value (_obj, cobj->name, "entries", &hdlv, NULL) || !hdlv)
    return 0;
  for (BITCODE_BS i = 0; i < num_entries; i++)
    {
      if (!hdlv[i])
        continue;
      Dwg_Object *hobj = dwg_resolve_handle (dwg, hdlv[i]->absolute_ref);
      if (!hobj || hobj->supertype != DWG_SUPERTYPE_OBJECT || !hobj->tio.object
          || !hobj->tio.object->tio.APPID)
        continue;
      if (dwg->header.from_version > R_12)
        {
          if (hdlv[i]->absolute_ref != handle->absolute_ref)
            continue;
        }
      else if (i != (BITCODE_BS)handle->r11_idx)
        continue;
      void *rec = hobj->tio.object->tio.APPID; /* any table record type */
      const char *name = hobj->name;
      /* A BLOCK_HEADER holds only the abbreviated name ("*D"); its BLOCK
         entity the whole one ("*D30"). */
      if (strcmp (table, "BLOCK") == 0 && hobj->fixedtype == DWG_TYPE_BLOCK_HEADER)
        {
          Dwg_Object *bo
              = dwg_ref_object (dwg, hobj->tio.object->tio.BLOCK_HEADER->block_entity);
          if (bo && bo->fixedtype == DWG_TYPE_BLOCK)
            {
              rec = bo->tio.entity->tio.BLOCK;
              name = bo->name;
            }
        }
      BITCODE_T s = NULL;
      if (!dwg_dynapi_entity_value (rec, name, "name", &s, NULL) || !s)
        return 0;
      *out_name = s;
      return 1;
    }
  return 0;
}

int
uncad_table_entry_index (Dwg_Data *dwg, const char *table, const Dwg_Object *entry)
{
  if (!dwg || !table || !entry)
    return -1;
  Dwg_Object_Ref *ctrl = dwg_ctrl_table (dwg, table);
  if (!ctrl)
    return -1;
  Dwg_Object *cobj = dwg_resolve_handle (dwg, ctrl->absolute_ref);
  if (!cobj || !dwg_obj_is_control (cobj))
    return -1;
  void *_obj = cobj->tio.object->tio.APPID_CONTROL; /* any control type */
  BITCODE_BS num_entries = 0;
  Dwg_Object_Ref **hdlv = NULL;
  if (!dwg_dynapi_entity_value (_obj, cobj->name, "num_entries", &num_entries, NULL)
      || !dwg_dynapi_entity_value (_obj, cobj->name, "entries", &hdlv, NULL) || !hdlv)
    return -1;
  for (BITCODE_BS i = 0; i < num_entries; i++)
    {
      if (hdlv[i] && dwg_resolve_handle (dwg, hdlv[i]->absolute_ref) == entry)
        return (int)i;
    }
  return -1;
}

int
uncad_dwg_is_pre_r13 (const Dwg_Data *dwg)
{
  if (!dwg)
    return 0;
  Dwg_Version_Type v = dwg->header.from_version;
  if (v == R_INVALID)
    v = dwg->header.version;
  return v < R_13;
}

int
uncad_dwg_is_r13_to_r2000 (const Dwg_Data *dwg)
{
  if (!dwg)
    return 0;
  return R_13b1 <= dwg->header.version && dwg->header.version <= R_2000;
}

int
uncad_dwg_is_r2010_or_later (const Dwg_Data *dwg)
{
  if (!dwg)
    return 0;
  Dwg_Version_Type v = dwg->header.from_version;
  if (v == R_INVALID)
    v = dwg->header.version;
  return v >= R_2010;
}

int
uncad_dwg_is_r2013_or_later (const Dwg_Data *dwg)
{
  if (!dwg)
    return 0;
  Dwg_Version_Type v = dwg->header.from_version;
  if (v == R_INVALID)
    v = dwg->header.version;
  return v >= R_2013b;
}

uint16_t
uncad_dwg_codepage (const Dwg_Data *dwg)
{
  if (!dwg)
    return 0;
  return dwg->header.codepage;
}

/* Whether the APPID record `handle` names is "ACAD". Its name is 8-bit or
 * UTF-16 depending on how the drawing was read (an R2007+ DWG, or an
 * importer that stored the file's width); "A" is never 0, so a 0 second
 * byte says which. */
static bool
uncad_appid_is_acad (const Dwg_Data *dwg, const Dwg_Handle *handle)
{
  if (!handle->value)
    return false;
  Dwg_Object *app = dwg_resolve_handle (dwg, handle->value);
  if (!app || app->fixedtype != DWG_TYPE_APPID || !app->tio.object
      || !app->tio.object->tio.APPID)
    return false;
  const Dwg_String *name = app->tio.object->tio.APPID->name;
  if (!name || name->len != 4)
    return false;
  if (name->width == 2)
    {
      const uint16_t *wide = (const uint16_t *)(const void *)name->str;
      return wide[0] == 'A' && wide[1] == 'C' && wide[2] == 'A' && wide[3] == 'D';
    }
  return memcmp (name->str, "ACAD", 4) == 0;
}

/* Whether EED item `d` is the string "DSTYLE", in its own width. */
static bool
uncad_eed_is_dstyle (const Dwg_Eed_Data *d)
{
  static const char want[] = "DSTYLE";
  if (!d || d->code != 0)
    return false;
  if (d->u.eed_0.is_tu)
    {
      if (d->u.eed_0_r2007.length != 6)
        return false;
      for (int i = 0; i < 6; i++)
        if (d->u.eed_0_r2007.string[i] != (DWGCHAR)want[i])
          return false;
      return true;
    }
  return d->u.eed_0.length == 6 && memcmp (d->u.eed_0.string, want, 6) == 0;
}

unsigned int
uncad_entity_style_overrides (const Dwg_Data *dwg, const Dwg_Object *obj,
                              uncad_style_override_t **out)
{
  *out = NULL;
  if (!dwg || !obj || obj->supertype != DWG_SUPERTYPE_ENTITY
      || !obj->tio.entity)
    return 0;
  const Dwg_Object_Entity *ent = obj->tio.entity;
  if (!ent->eed || ent->num_eed == 0)
    return 0;

  bool acad = false;
  BITCODE_BL start = 0, end = 0;
  bool found = false;
  for (BITCODE_BL i = 0; i < ent->num_eed && !found; i++)
    {
      const Dwg_Eed *e = &ent->eed[i];
      if (e->size)
        acad = uncad_appid_is_acad (dwg, &e->handle);
      if (acad && uncad_eed_is_dstyle (e->data))
        {
          start = i + 1;
          /* The opening brace. */
          if (start < ent->num_eed && ent->eed[start].data
              && ent->eed[start].data->code == 2
              && ent->eed[start].data->u.eed_2.close == 0)
            start++;
          end = start;
          while (end < ent->num_eed && ent->eed[end].data
                 && !(ent->eed[end].data->code == 2))
            end++;
          found = true;
        }
    }
  if (!found || end <= start)
    return 0;

  unsigned int capacity = (unsigned int)((end - start) / 2);
  if (capacity == 0)
    return 0;
  uncad_style_override_t *list
      = calloc (capacity, sizeof (uncad_style_override_t));
  if (!list)
    return 0;
  unsigned int n = 0;
  for (BITCODE_BL i = start; i + 1 < end; i += 2)
    {
      const Dwg_Eed_Data *var = ent->eed[i].data;
      const Dwg_Eed_Data *val = ent->eed[i + 1].data;
      if (!var || !val || var->code != 70)
        break;
      uncad_style_override_t *o = &list[n];
      o->variable = var->u.eed_70.rs;
      switch (val->code)
        {
        case 40:
          o->kind = 0;
          o->real = val->u.eed_40.real;
          break;
        case 70:
          o->kind = 1;
          o->integer = (int16_t)val->u.eed_70.rs;
          break;
        case 71:
          o->kind = 1;
          o->integer = (int32_t)val->u.eed_71.rl;
          break;
        case 0:
          o->kind = 2;
          o->text_is_wide = val->u.eed_0.is_tu ? 1 : 0;
          if (o->text_is_wide)
            {
              o->text = (const char *)val->u.eed_0_r2007.string;
              o->text_len = val->u.eed_0_r2007.length;
            }
          else
            {
              o->text = val->u.eed_0.string;
              o->text_len = val->u.eed_0.length;
            }
          break;
        case 5:
          o->kind = 3;
          o->handle = val->u.eed_5.entity;
          break;
        default:
          goto done;
        }
      n++;
    }
done:
  if (n == 0)
    {
      free (list);
      return 0;
    }
  *out = list;
  return n;
}

void
uncad_free_style_overrides (uncad_style_override_t *list)
{
  free (list);
}

unsigned long
uncad_table_get_cells (void *entity, uncad_table_cell_t **out)
{
  *out = NULL;
  if (!entity)
    return 0;
  Dwg_Entity_TABLE *table = (Dwg_Entity_TABLE *)entity;
  if (!table->cells || table->num_rows == 0 || table->num_cols == 0)
    return 0;
  /* A count past what a drawing's table can hold is not a table. */
  unsigned long long count
      = (unsigned long long)table->num_rows * table->num_cols;
  if (count > 4000000ULL)
    return 0;
  uncad_table_cell_t *cells = calloc ((size_t)count, sizeof (uncad_table_cell_t));
  if (!cells)
    return 0;
  for (unsigned long long i = 0; i < count; i++)
    {
      const Dwg_TABLE_Cell *src = &table->cells[i];
      cells[i].type = src->type;
      cells[i].is_merged_value = src->is_merged_value;
      cells[i].merged_width_flag = src->merged_width_flag;
      cells[i].merged_height_flag = src->merged_height_flag;
      cells[i].text_value = src->text_value;
      cells[i].value_flags = src->value.flags;
      cells[i].value_data_type = src->value.data_type;
      cells[i].value_string = src->value.value_string;
      cells[i].data_string = src->value.data_string;
    }
  *out = cells;
  return (unsigned long)count;
}

void
uncad_table_free_cells (uncad_table_cell_t *cells)
{
  free (cells);
}
