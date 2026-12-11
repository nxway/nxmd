"""Extend only the original diagnostic allocation ledger in an injected scratch checkout."""
import argparse
from pathlib import Path


DENSE = ('wrapped', 'heights', 'backgrounds', 'tables', 'maps', 'marks', 'inline_maths', 'wrap_rows', 'rtl_rows')
OLD_FIELDS = 'let fields=[cap!(out.wrapped),cap!(out.heights),cap!(out.widgets),cap!(out.backgrounds),cap!(out.tables),cap!(out.maps),cap!(out.marks),cap!(out.inline_maths),cap!(out.wrap_rows),cap!(out.rtl_rows)];'
OLD_OUTPUT = r'''crate::memdiag::line(format_args!("{{\"rows\":{},\"row_capacity\":{},\"channel_bytes\":{:?},\"glyph_rc_size\":{},\"grid_input\":{}}}",out.wrapped.len(),out.wrapped.capacity(),fields,std::mem::size_of::<WrappedLine>(),region_cols.len()));'''
NEW_OUTPUT = r'''crate::memdiag::line(format_args!(
            "{{\"rows\":{},\"row_capacity\":{},\"channel_bytes\":{:?},\"glyph_rc_size\":{},\"grid_input\":{},\"dense_capacities\":{:?},\"widget_rows\":{},\"widget_slot_bytes\":{},\"widget_slots_per_page\":{},\"widget_directory_len\":{},\"widget_directory_capacity\":{},\"widget_directory_slot_bytes\":{},\"widget_directory_bytes\":{},\"widget_pages\":{},\"widget_payload_bytes\":{}}}",
            out.wrapped.len(),out.wrapped.capacity(),fields,std::mem::size_of::<WrappedLine>(),region_cols.len(),dense_capacities,
            widget_rows,std::mem::size_of::<Option<Block>>(),slots_per_page,directory_len,directory_cap,directory_slot_bytes,directory_bytes,pages,payload_bytes));'''


def adapt(root, side):
    p = root / 'vendor/zorite-editor/src/element.rs'
    text = p.read_text(encoding='utf-8')
    first = 'let dense_capacities=[' + ','.join('out.' + f + '.capacity()' for f in DENSE) + '];\n'
    if side == 'baseline':
        first += '''let widget_rows = out.widgets.len();
          let (directory_len, directory_cap, directory_slot_bytes, directory_bytes, slots_per_page, pages) = (0usize,0usize,0usize,0usize,0usize,0usize);
          let payload_bytes = cap!(out.widgets);'''
    else:
        first += '''let widget_rows = out.widgets.len;
          let slots_per_page = WidgetRows::PAGE;
          let directory_len = out.widgets.pages.len();
          let directory_cap = out.widgets.pages.capacity();
          let directory_slot_bytes = std::mem::size_of::<Option<Box<[Option<Block>; WidgetRows::PAGE]>>>();
          let directory_bytes = directory_cap * directory_slot_bytes;
          let pages = out.widgets.pages.iter().flatten().count();
          let payload_bytes: usize = out.widgets.pages.iter().flatten().map(|page| std::mem::size_of_val(page.as_ref())).sum();'''
    fields = OLD_FIELDS.replace('cap!(out.widgets)', 'directory_bytes + payload_bytes')
    for old, new in ((OLD_FIELDS, first + '\n          ' + fields), (OLD_OUTPUT, NEW_OUTPUT)):
        if text.count(old) != 1:
            raise ValueError(f'pinned capacity observer did not match in {p}')
        text = text.replace(old, new)
    p.write_text(text, encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('checkout', type=Path)
    parser.add_argument('side', choices=('baseline', 'candidate'))
    args = parser.parse_args()
    adapt(args.checkout, args.side)
