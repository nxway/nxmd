"""Install the same extra positive-math and physical/access observers in both diagnostic subjects."""
import argparse
from pathlib import Path
p=argparse.ArgumentParser(description=__doc__);p.add_argument('subject',type=Path);p.add_argument('variant',choices=['dense','pages','lazy']);a=p.parse_args()
member=a.subject/'src/ui/navigation_tests.rs';x=member.read_text();needle='    point("open-return");';assert x.count(needle)==1
x=x.replace(needle,'''    if std::fs::read_to_string(&path).unwrap().starts_with("PERF03-MATH") {
        // Controlled raster of an equals sign. Both inline and display math
        // must pass the real editor recognizer and provider contracts.
        let glyph = image::RgbaImage::from_fn(11, 7, |x,y| {
            image::Rgba([255,255,255,if (1..10).contains(&x) && (y==2 || y==4) {255} else {0}])
        });
        let rendered=std::sync::Arc::new(gpui::RenderImage::new([image::Frame::new(glyph)]));
        lab.view.update(cx, |s,_,cx| {
            s.tabs[index].editor().unwrap().clone().update(cx, |e,_| {
                e.set_block_math_provider(move |expr| (expr.trim()=="=").then(|| (rendered.clone(), 11.,7.)));
                e.set_block_math_em(7.);
            });
        }).unwrap();
    }
'''+needle);member.write_text(x)
file=a.subject/'vendor/zorite-editor/src/publication.rs';x=file.read_text();needle='    let hashes = fields.map(|h| h.finish());';assert x.count(needle)==1
if a.variant in ('dense','lazy'):
    stats='let physical_pages=0usize; let slots=doc.widgets.capacity(); let directory_slots=0usize; let bytes=slots*std::mem::size_of::<Option<Block>>();'
    if a.variant=='lazy': stats=stats.replace('widgets.capacity()', 'widgets.dense.capacity()')
else:
    stats='let physical_pages=doc.widgets.pages.iter().flatten().count(); let slots=physical_pages*WidgetRows::PAGE; let directory_slots=doc.widgets.pages.capacity(); let bytes=doc.widgets.backing_bytes();'
x=x.replace(needle,needle+'\n    '+stats+'''\n    let mut positives=[0usize; 5];
    for i in 0..n {
        match &doc.widgets[i] {
            Some(Block::Chip{..})=>positives[0]+=1,
            Some(Block::Image(img)) if img.resizable=>positives[1]+=1,
            Some(Block::Image(_))=>positives[2]+=1,
            Some(Block::Properties(_))=>positives[3]+=1,
            None=>(),
        }
        positives[4]+=doc.inline_maths[i].len();
    }
    crate::memdiag::line(format_args!("{{\\\"physical_rows\\\":{n},\\\"pages\\\":{physical_pages},\\\"payload_slots\\\":{slots},\\\"directory_slots\\\":{directory_slots},\\\"backing_bytes\\\":{bytes},\\\"positives\\\":{positives:?}}}"));
    if n==4096 && std::env::var_os("PERF03_READS").is_some() {
        let mut checksum=[0usize;2];
        let mut times=[0u128;2];
        for (k,random) in [false,true].into_iter().enumerate(){
            // Fixed odd permutation visits every logical row exactly once per sweep.
            let start=std::time::Instant::now();
            for round in 0..128usize {
                for j in 0..n {
                    let i=if random {(j*2053+round*17)&4095} else {j};
                    checksum[k]+=usize::from(std::hint::black_box(&doc.widgets[i]).is_some());
                }
            }
            times[k]=start.elapsed().as_nanos();
        }
        assert_eq!(checksum[0],128*positives[..4].iter().sum::<usize>());
        assert_eq!(checksum[0],checksum[1]);
        crate::memdiag::line(format_args!("{{\\\"read_ns\\\":{times:?},\\\"operations\\\":{},\\\"checksum\\\":{}}}",128*n,checksum[0]));
    }
''');file.write_text(x)
