package tr.pitlane.ugeditor;
import java.io.*;import java.util.*;
public class CatalogCheck{
 public static void main(String[] args)throws Exception{
 try(FileInputStream s=new FileInputStream("fixture.iso")){
 VisualSource src=new VisualSource(s.getChannel());Map<String,byte[]> r=src.catalog("206");
 if(r.size()!=6)throw new IOException();
 for(String k:r.keySet())System.out.println(k+" "+Base64.getEncoder().encodeToString(r.get(k)));
 }
 }}
