use std::io::Cursor;

use quick_xml::{
    Reader,
    Writer,
    events::{
        BytesStart,
        Event,
    },
};

use super::{
    ConditionalFormattingRule,
    DifferentialFormats,
    SequenceOfReferences,
};
use crate::{
    reader::driver::{
        get_attribute,
        xml_read_loop,
    },
    traits::AdjustmentCoordinate,
    writer::driver::{
        write_end_tag,
        write_start_tag,
    },
};

#[derive(Default, Debug, Clone)]
pub struct ConditionalFormatting {
    sequence_of_references: SequenceOfReferences,
    conditional_collection: Vec<ConditionalFormattingRule>,
}

impl ConditionalFormatting {
    #[inline]
    #[must_use]
    pub fn sequence_of_references(&self) -> &SequenceOfReferences {
        &self.sequence_of_references
    }

    #[inline]
    #[must_use]
    #[deprecated(since = "3.0.0", note = "Use sequence_of_references()")]
    pub fn get_sequence_of_references(&self) -> &SequenceOfReferences {
        self.sequence_of_references()
    }

    #[inline]
    pub fn sequence_of_references_mut(&mut self) -> &mut SequenceOfReferences {
        &mut self.sequence_of_references
    }

    #[inline]
    #[deprecated(since = "3.0.0", note = "Use sequence_of_references_mut()")]
    pub fn get_sequence_of_references_mut(&mut self) -> &mut SequenceOfReferences {
        self.sequence_of_references_mut()
    }

    #[inline]
    pub fn set_sequence_of_references(&mut self, value: SequenceOfReferences) -> &mut Self {
        self.sequence_of_references = value;
        self
    }

    #[inline]
    #[must_use]
    pub fn conditional_collection(&self) -> &[ConditionalFormattingRule] {
        &self.conditional_collection
    }

    #[inline]
    #[must_use]
    #[deprecated(since = "3.0.0", note = "Use conditional_collection()")]
    pub fn get_conditional_collection(&self) -> &[ConditionalFormattingRule] {
        self.conditional_collection()
    }

    #[inline]
    pub fn conditional_collection_mut(&mut self) -> &mut Vec<ConditionalFormattingRule> {
        &mut self.conditional_collection
    }

    #[inline]
    #[deprecated(since = "3.0.0", note = "Use conditional_collection_mut()")]
    pub fn get_conditional_collection_mut(&mut self) -> &mut Vec<ConditionalFormattingRule> {
        self.conditional_collection_mut()
    }

    #[inline]
    pub fn set_conditional_collection(
        &mut self,
        value: impl Into<Vec<ConditionalFormattingRule>>,
    ) -> &mut Self {
        self.conditional_collection = value.into();
        self
    }

    #[inline]
    pub fn add_conditional_collection(&mut self, value: ConditionalFormattingRule) -> &mut Self {
        self.conditional_collection.push(value);
        self
    }

    pub(crate) fn set_attributes<R: std::io::BufRead>(
        &mut self,
        reader: &mut Reader<R>,
        e: &BytesStart,
        differential_formats: &DifferentialFormats,
    ) -> crate::Result<()> {
        if let Some(v) = get_attribute(e, b"sqref") {
            self.sequence_of_references.set_sqref(v);
        }

        xml_read_loop!(
            reader,
            ref n @ (Event::Empty(ref e) | Event::Start(ref e)) => {
                let is_empty = matches!(n, Event::Empty(_));
                if e.name().into_inner() == b"cfRule" {
                    let mut obj = ConditionalFormattingRule::default();
                    obj.set_attributes(reader, e, differential_formats, is_empty)?;
                    self.conditional_collection.push(obj);
                }
            },
            Event::End(ref e) => {
                if e.name().into_inner() == b"conditionalFormatting" {
                    return Ok(())
                }
            },
            Event::Eof => panic!("Error: Could not find {} end element", "conditionalFormatting")
        );
    }

    pub(crate) fn write_to(
        &self,
        writer: &mut Writer<Cursor<Vec<u8>>>,
        differential_formats: &mut DifferentialFormats,
    ) {
        let is_inner = !self.conditional_collection.is_empty();

        // conditionalFormatting
        let mut attributes: crate::structs::AttrCollection = Vec::new();

        let sequence_of_references = &self.sequence_of_references.get_sqref();
        attributes.push(("sqref", sequence_of_references).into());

        write_start_tag(writer, "conditionalFormatting", attributes, !is_inner);

        if is_inner {
            // cfRule
            for v in &self.conditional_collection {
                v.write_to(writer, differential_formats);
            }

            write_end_tag(writer, "conditionalFormatting");
        }
    }
}
impl ConditionalFormatting {
    /// Moves the references in the rule formulas of a conditional format on
    /// `sheet_name`.
    pub(crate) fn adjustment_insert_formulas(
        &mut self,
        sheet_name: &str,
        root_col_num: u32,
        offset_col_num: u32,
        root_row_num: u32,
        offset_row_num: u32,
    ) {
        self.adjust_formulas(|text| {
            crate::helper::formula::adjustment_insert_rule_formula(
                text,
                sheet_name,
                root_col_num,
                offset_col_num,
                root_row_num,
                offset_row_num,
            )
        });
    }

    pub(crate) fn adjustment_remove_formulas(
        &mut self,
        sheet_name: &str,
        root_col_num: u32,
        offset_col_num: u32,
        root_row_num: u32,
        offset_row_num: u32,
    ) {
        self.adjust_formulas(|text| {
            crate::helper::formula::adjustment_remove_rule_formula(
                text,
                sheet_name,
                root_col_num,
                offset_col_num,
                root_row_num,
                offset_row_num,
            )
        });
    }

    fn adjust_formulas(&mut self, adjust: impl Fn(&str) -> String) {
        for rule in &mut self.conditional_collection {
            for formula in rule.formulas_mut() {
                let text = adjust(&formula.address_str());
                formula.set_address_str(text);
            }
        }
    }
}

impl AdjustmentCoordinate for ConditionalFormatting {
    #[inline]
    fn adjustment_insert_coordinate(
        &mut self,
        root_col_num: u32,
        offset_col_num: u32,
        root_row_num: u32,
        offset_row_num: u32,
    ) {
        self.sequence_of_references.adjustment_insert_coordinate(
            root_col_num,
            offset_col_num,
            root_row_num,
            offset_row_num,
        );
    }

    #[inline]
    fn adjustment_remove_coordinate(
        &mut self,
        root_col_num: u32,
        offset_col_num: u32,
        root_row_num: u32,
        offset_row_num: u32,
    ) {
        self.sequence_of_references.adjustment_remove_coordinate(
            root_col_num,
            offset_col_num,
            root_row_num,
            offset_row_num,
        );
    }

    #[inline]
    fn is_remove_coordinate(
        &self,
        root_col_num: u32,
        offset_col_num: u32,
        root_row_num: u32,
        offset_row_num: u32,
    ) -> bool {
        self.sequence_of_references.is_remove_coordinate(
            root_col_num,
            offset_col_num,
            root_row_num,
            offset_row_num,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(xml: &str) -> ConditionalFormatting {
        let mut reader = Reader::from_str(xml);
        let Ok(Event::Start(e)) = reader.read_event() else {
            panic!("conditionalFormatting element not found");
        };
        let mut obj = ConditionalFormatting::default();
        obj.set_attributes(&mut reader, &e, &DifferentialFormats::default())
            .unwrap();
        obj
    }

    fn write(obj: &ConditionalFormatting) -> String {
        let mut writer = Writer::new(Cursor::new(Vec::new()));
        obj.write_to(&mut writer, &mut DifferentialFormats::default());
        String::from_utf8(writer.into_inner().into_inner()).unwrap()
    }

    #[test]
    fn rules_survive_round_trip() {
        for rule in [
            r#"<cfRule type="cellIs" operator="between" priority="1"><formula>10</formula><formula>30</formula></cfRule>"#,
            r#"<cfRule type="containsText" operator="containsText" text="R&amp;D" priority="1"><formula>NOT(ISERROR(SEARCH(&quot;R&amp;D&quot;,A1)))</formula></cfRule>"#,
            r#"<cfRule type="iconSet" priority="1"><iconSet iconSet="3Flags" showValue="0" percent="0" reverse="1"><cfvo type="num" val="0"/><cfvo type="num" val="5" gte="0"/><cfvo type="num" val="9"/></iconSet></cfRule>"#,
        ] {
            let xml =
                format!(r#"<conditionalFormatting sqref="A1:A9">{rule}</conditionalFormatting>"#);
            assert_eq!(write(&read(&xml)), xml);
        }
    }

    #[test]
    fn both_formulas_move_with_rows_and_columns() {
        let mut obj = read(
            r#"<conditionalFormatting sqref="A1:A9"><cfRule type="cellIs" operator="between" priority="1"><formula>$C$2</formula><formula>$C$5</formula></cfRule></conditionalFormatting>"#,
        );

        obj.adjustment_insert_formulas("Sheet1", 1, 1, 1, 2);
        let rule = &obj.conditional_collection()[0];
        assert_eq!(rule.formula().unwrap().address_str(), "$D$4");
        assert_eq!(rule.formula2().unwrap().address_str(), "$D$7");

        obj.adjustment_remove_formulas("Sheet1", 1, 1, 1, 2);
        let rule = &obj.conditional_collection()[0];
        assert_eq!(rule.formula().unwrap().address_str(), "$C$2");
        assert_eq!(rule.formula2().unwrap().address_str(), "$C$5");
    }
}
