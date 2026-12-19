// Synthetic ISO directory and two test kits. Empty sectors are zero-filled.
pub fn catalog() -> Vec<u8> {
    let mut disc = vec![0u8; 36 * 2048];
    disc[32768..32774].copy_from_slice(&[1, 67, 68, 48, 48, 49]);
    disc[32897..32898].copy_from_slice(&[8]);
    disc[32924..32925].copy_from_slice(&[34]);
    disc[32926..32927].copy_from_slice(&[18]);
    disc[32935..32936].copy_from_slice(&[8]);
    disc[32949..32950].copy_from_slice(&[2]);
    disc[32956..32957].copy_from_slice(&[1]);
    disc[36864..36865].copy_from_slice(&[41]);
    disc[36866..36867].copy_from_slice(&[19]);
    disc[36875..36876].copy_from_slice(&[8]);
    disc[36889..36890].copy_from_slice(&[2]);
    disc[36896..36905].copy_from_slice(&[8, 80, 83, 80, 95, 71, 65, 77, 69]);
    disc[38912..38913].copy_from_slice(&[39]);
    disc[38914..38915].copy_from_slice(&[20]);
    disc[38923..38924].copy_from_slice(&[8]);
    disc[38937..38938].copy_from_slice(&[2]);
    disc[38944..38951].copy_from_slice(&[6, 83, 89, 83, 68, 73, 82]);
    disc[40960..40961].copy_from_slice(&[46]);
    disc[40962..40963].copy_from_slice(&[21]);
    disc[40970..40972].copy_from_slice(&[25, 3]);
    disc[40992..41007].copy_from_slice(&[
        13, 103, 97, 114, 97, 103, 101, 46, 110, 50, 103, 114, 59, 49, 44,
    ]);
    disc[41008..41009].copy_from_slice(&[22]);
    disc[41016..41017].copy_from_slice(&[204]);
    disc[41038..41051]
        .copy_from_slice(&[11, 114, 105, 109, 115, 46, 110, 50, 114, 109, 59, 49, 53]);
    disc[41052..41053].copy_from_slice(&[23]);
    disc[41060..41061].copy_from_slice(&[72]);
    disc[41082..41104].copy_from_slice(&[
        20, 118, 105, 110, 121, 108, 115, 45, 80, 69, 85, 71, 79, 84, 46, 110, 50, 118, 99, 59, 49,
        45,
    ]);
    disc[41105..41106].copy_from_slice(&[24]);
    disc[41113..41115].copy_from_slice(&[68, 7]);
    disc[41135..41149].copy_from_slice(&[
        12, 116, 114, 117, 110, 107, 46, 110, 50, 116, 99, 59, 49, 49,
    ]);
    disc[41150..41151].copy_from_slice(&[25]);
    disc[41158..41159].copy_from_slice(&[45]);
    disc[41180..41198].copy_from_slice(&[
        16, 112, 97, 114, 116, 110, 97, 109, 101, 115, 46, 110, 50, 112, 110, 59, 49, 49,
    ]);
    disc[41199..41200].copy_from_slice(&[26]);
    disc[41207..41208].copy_from_slice(&[36]);
    disc[41229..41246].copy_from_slice(&[
        16, 114, 105, 109, 115, 116, 121, 108, 101, 115, 46, 110, 50, 114, 115, 59, 49,
    ]);
    disc[43008..43013].copy_from_slice(&[78, 50, 71, 82, 8]);
    disc[43016..43017].copy_from_slice(&[1]);
    disc[43020..43026].copy_from_slice(b"PEUGOT");
    disc[43036..43051].copy_from_slice(&[2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 127]);
    disc[43053..43058].copy_from_slice(b"KIT01");
    disc[43077..43082].copy_from_slice(b"KIT03");
    disc[43101..43106].copy_from_slice(b"Body2");
    disc[43125..43130].copy_from_slice(b"Body3");
    disc[43149..43154].copy_from_slice(b"Body4");
    disc[43173..43178].copy_from_slice(b"Body5");
    disc[43197..43202].copy_from_slice(b"Body6");
    disc[43221..43226].copy_from_slice(b"Body7");
    disc[43245..43250].copy_from_slice(b"Body8");
    disc[43269..43274].copy_from_slice(b"Body9");
    disc[43293..43299].copy_from_slice(b"Body10");
    disc[43317..43323].copy_from_slice(b"Body11");
    disc[43341..43347].copy_from_slice(b"Body12");
    disc[43365..43371].copy_from_slice(b"Body13");
    disc[43389..43394].copy_from_slice(b"KIT03");
    disc[43413..43418].copy_from_slice(b"KIT01");
    disc[43437..43442].copy_from_slice(b"KIT01");
    disc[43461..43466].copy_from_slice(b"KIT03");
    disc[43485..43491].copy_from_slice(b"Body18");
    disc[43509..43515].copy_from_slice(b"Body19");
    disc[43533..43539].copy_from_slice(b"Body20");
    disc[43557..43563].copy_from_slice(b"Body21");
    disc[43581..43587].copy_from_slice(b"KITW01");
    disc[43605..43611].copy_from_slice(b"Body23");
    disc[43629..43635].copy_from_slice(b"Body24");
    disc[43653..43659].copy_from_slice(b"Body25");
    disc[43677..43683].copy_from_slice(b"Body26");
    disc[43701..43707].copy_from_slice(b"Body27");
    disc[43725..43726].copy_from_slice(&[1]);
    disc[43729..43733].copy_from_slice(b"Logo");
    disc[43777..43782].copy_from_slice(b"Brand");
    disc[45056..45061].copy_from_slice(&[78, 50, 82, 77, 3]);
    disc[45064..45065].copy_from_slice(&[1]);
    disc[45068..45069].copy_from_slice(&[2]);
    disc[45072..45078].copy_from_slice(b"PEUGOT");
    disc[45089..45090].copy_from_slice(&[24]);
    disc[45172..45177].copy_from_slice(b"Wrong");
    disc[45196..45201].copy_from_slice(&[1, 2, 17, 32, 210]);
    disc[45204..45205].copy_from_slice(&[40]);
    disc[45208..45209].copy_from_slice(&[250]);
    disc[45212..45213].copy_from_slice(&[40]);
    disc[45216..45221].copy_from_slice(b"Sport");
    disc[45240..45245].copy_from_slice(&[1, 2, 17, 24, 210]);
    disc[45248..45249].copy_from_slice(&[40]);
    disc[45252..45253].copy_from_slice(&[250]);
    disc[45256..45257].copy_from_slice(&[40]);
    disc[47104..47109].copy_from_slice(&[78, 50, 86, 67, 1]);
    disc[47112..47113].copy_from_slice(&[1]);
    disc[47116..47122].copy_from_slice(b"Flames");
    disc[47140..47144].copy_from_slice(b"Fire");
    disc[49152..49157].copy_from_slice(&[78, 50, 84, 67, 1]);
    disc[49160..49161].copy_from_slice(&[2]);
    disc[49164..49165].copy_from_slice(&[1]);
    disc[49176..49181].copy_from_slice(b"Empty");
    disc[49224..49231].copy_from_slice(b"Speaker");
    disc[49264..49270].copy_from_slice(b"PEUGOT");
    disc[49280..49283].copy_from_slice(&[1, 2, 3]);
    disc[51200..51205].copy_from_slice(&[78, 50, 80, 78, 1]);
    disc[51208..51209].copy_from_slice(&[2]);
    disc[51212..51213].copy_from_slice(&[13]);
    disc[51216..51221].copy_from_slice(&[223, 118, 5, 196, 7]);
    disc[51224..51228].copy_from_slice(&[77, 146, 232, 222]);
    disc[51232..51238].copy_from_slice(b"SNYPER");
    disc[51239..51244].copy_from_slice(b"VAPOR");
    disc[53248..53253].copy_from_slice(&[78, 50, 82, 83, 1]);
    disc[53256..53257].copy_from_slice(&[1]);
    disc[53260..53262].copy_from_slice(&[1, 2]);
    disc[53264..53272].copy_from_slice(b"GRAVIS I");
    disc
}
