pub fn prep_update_fields(columns: &'static [&'static str], data: &Vec<String>) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    for (i, col) in columns.iter().enumerate() {
        let mut field = String::new();
        field += &col.to_string();
        field += " = '";
        field += &data[i].to_string();
        field += "'";
        fields.push(field);
    }
    fields
}

#[test]
fn test_prep_update_fields() {
    let fx_columns: &'static [&'static str] = &["field1", "field2"];
    let fx_values = vec![String::from("value1"), String::from("value2")];
    let want = vec!["field1 = 'value1'", "field2 = 'value2'"];
    let got = prep_update_fields(&fx_columns, &fx_values);
    assert_eq!(want, got)
}
