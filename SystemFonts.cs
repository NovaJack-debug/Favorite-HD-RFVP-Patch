using System;
using System.IO;
using System.Collections.Generic;
using System.Text;

// Keep one representative face per family. Match RFVP's preferred family name
// and prefer a regular, upright face when a family has several styles.
public sealed class FvpSystemFace {
    public string Path, Family;
    public int Index, Offset, Priority;
    static int U16(byte[] b,int p){return b[p]*256+b[p+1];}
    static uint U32(byte[] b,int p){return ((uint)U16(b,p)<<16)|(uint)U16(b,p+2);}
    static void Put(byte[] b,int p,uint v){for(int i=3;i>=0;i--){b[p+i]=(byte)v;v>>=8;}}
    static int Table(byte[] b,int f,string tag){
        for(int i=0;i<U16(b,f+4);i++){int p=f+12+16*i;if(Encoding.ASCII.GetString(b,p,4)==tag)return checked((int)U32(b,p+8));}
        return -1;
    }
    public static FvpSystemFace[] Inspect(string path){
        byte[] b=File.ReadAllBytes(path);
        bool collection=U32(b,0)==0x74746366;
        int count=collection?checked((int)U32(b,8)):1;
        var list=new List<FvpSystemFace>();
        for(int i=0;i<count;i++){
            int f=collection?checked((int)U32(b,12+i*4)):0;
            int n=Table(b,f,"name"),os=Table(b,f,"OS/2");
            if(n<0)continue;
            int best=-1;string family=null;
            for(int j=0;j<U16(b,n+2);j++){
                int p=n+6+12*j,platform=U16(b,p),enc=U16(b,p+2),lang=U16(b,p+4),id=U16(b,p+6);
                if((platform!=0 && platform!=3 && platform!=1)||(id!=1 && id!=4 && id!=16))continue;
                int score=(id==16?300:id==1?200:100)+(platform==3?50:platform==0?40:10);
                if(platform==3){if(enc==1||enc==10)score+=10;score+=lang==1041?10:lang==1033?9:0;}
                if(score<best)continue;
                var encoding=platform==1?Encoding.ASCII:Encoding.BigEndianUnicode;
                string value=encoding.GetString(b,n+U16(b,n+4)+U16(b,p+10),U16(b,p+8)).Trim('\0',' ');
                if(value.Length>0){family=value;best=score;}
            }
            if(family==null)continue;
            int rank=os<0?2000:Math.Abs(400-U16(b,os+4))+((U16(b,os+62)&1)!=0?1000:0);
            list.Add(new FvpSystemFace{Path=path,Family=family,Index=i,Offset=f,Priority=rank});
        }
        return list.ToArray();
    }
    static uint Sum(byte[] b,int p,int length){uint sum=0;for(int i=0;i<length;i+=4)sum=unchecked(sum+U32(b,p+i));return sum;}
    public void Export(string target){
        if(Offset==0||Index==0){File.Copy(Path,target);return;}
        // RFVP loads the first face in a TTC. Materialize later faces with
        // their shared tables and correct standalone sfnt offsets/checksum.
        byte[] b=File.ReadAllBytes(Path);
        int n=U16(b,Offset+4),header=12+16*n,size=header;
        for(int i=0;i<n;i++)size=checked(size+(((int)U32(b,Offset+24+i*16)+3)&~3));
        byte[] result=new byte[size];Buffer.BlockCopy(b,Offset,result,0,header);
        int pos=header,head=-1;
        for(int i=0;i<n;i++){
            int p=12+16*i,len=checked((int)U32(result,p+12));
            Buffer.BlockCopy(b,checked((int)U32(result,p+8)),result,pos,len);
            Put(result,p+8,(uint)pos);
            if(Encoding.ASCII.GetString(result,p,4)=="head"){head=pos;Put(result,head+8,0);}
            Put(result,p+4,Sum(result,pos,len));pos+=(len+3)&~3;
        }
        if(head>=0)Put(result,head+8,unchecked(0xB1B0AFBAu-Sum(result,0,size)));
        File.WriteAllBytes(target,result);
    }
}
