package tr.pitlane.ugeditor;
import java.text.Normalizer;
import java.util.Locale;

final class LanguageFilter {
 static String fold(String value) {
  String lower=value.trim().toLowerCase(Locale.ROOT).replace('ı','i').replace('_','-');
  return Normalizer.normalize(lower,Normalizer.Form.NFD).replaceAll("\\p{InCombiningDiacriticalMarks}+","");
 }
}
