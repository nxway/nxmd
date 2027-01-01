# Native input through presentation, in a disposable note. Observe the actual
# match color in the document (the panel count alone cannot acknowledge reveal).
Add-Type -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.Runtime.InteropServices -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public static class FindFrame {
    public static int[] Ink(Bitmap b,int x,int y) {
        for(int j=y+85;j<Math.Min(b.Height,y+640);j+=2){
            int run=0;
            for(int i=x+10;i<Math.Min(b.Width,x+875);i+=2){
                var c=b.GetPixel(i,j);
                // Graphite current-match fill on the body or table.
                if((c.ToArgb() & 0xffffff)==0x784e19){
                    if(++run>=8)return new[]{i-14-x,j-y};
                }else run=0;
            }
        }
        return new[]{-1,-1};
    }
}
'@
