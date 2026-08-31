use dioxus::prelude::*;
use std::collections::HashMap;

#[derive(Clone, PartialEq)]
pub struct Record {
    pub id: i64,
    pub location: String,
    pub sku: String,
    pub batch: String,
    pub description: String,
    // Allows dynamic columns for imported data
    pub extra_cols: HashMap<String, String>,
}

#[derive(Clone, PartialEq)]
pub struct Column {
    pub key: String,
    pub name: String,
}

#[derive(Clone, PartialEq)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub format: String,
    pub columns: Vec<Column>,
    pub records: Vec<Record>,
}

#[derive(Clone, PartialEq)]
pub struct Template {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub size: String,
    pub zpl: String,
}

#[derive(Clone, PartialEq)]
pub struct Printer {
    pub name: String,
    pub driver_name: String,
    pub port_name: String,
    pub status: i32,
}

#[derive(Clone, PartialEq)]
pub struct AppState {
    pub datasets: Vec<Dataset>,
    pub selected_dataset_id: String,
    
    pub templates: Vec<Template>,
    pub selected_template_id: i64,
    
    pub selected_record_id: Option<i64>,
    pub search_term: String,
    
    pub zpl: String,
    pub copies: i32,
    
    pub printers: Vec<Printer>,
    pub selected_printer_name: String,
    pub printer_connection_status: String, // "unknown", "connecting", "online"
    
    pub notice: String,
    pub is_printing: bool,
    
    pub toast_message: Option<String>,
}

impl AppState {
    pub fn new() -> Self {
        let initial_records = vec![
            Record { id: 1, location: "Aisle-01-Shelf-B".into(), sku: "SKU-10234".into(), batch: "B-24091".into(), description: "Stainless fasteners".into(), extra_cols: HashMap::new() },
            Record { id: 2, location: "Aisle-02-Shelf-A".into(), sku: "SKU-88213".into(), batch: "B-24104".into(), description: "Cable management kit".into(), extra_cols: HashMap::new() },
            Record { id: 3, location: "Recv-Dock-01".into(), sku: "SKU-S5501".into(), batch: "IN-73620".into(), description: "Inbound pallet".into(), extra_cols: HashMap::new() },
            Record { id: 4, location: "Aisle-07-Bin-C".into(), sku: "SKU-44108".into(), batch: "B-24088".into(), description: "Poly mailers".into(), extra_cols: HashMap::new() },
            Record { id: 5, location: "Cold-Room-02".into(), sku: "SKU-71006".into(), batch: "CR-03218".into(), description: "Insulated liner".into(), extra_cols: HashMap::new() },
        ];
        
        let zpl_shipping = "^XA\n^FO50,50^A0N,42,42^FDLocation: [LOC_NAME]^FS\n^FO50,120^A0N,45,40^FDSKU: [SKU_CODE]^FS\n^FO50,200^A0N,30,30^FDBatch: [BATCH]^FS\n^FO50,260^BY3^BCN,100,Y,N,N\n^FD[SKU_CODE]^FS\n^XZ".to_string();
        let zpl_barcode = "^XA\n^PW406\n^LL203\n^FO20,20^A0N,28,28^FD[SKU_CODE]^FS\n^FO20,60^BY2^BCN,65,Y,N,N^FD[SKU_CODE]^FS\n^FO20,150^A0N,22,22^FDLoc: [LOC_NAME] | [BATCH]^FS\n^XZ".to_string();
        let zpl_product = "^XA\n^PW609\n^LL406\n^FO40,35^A0N,36,36^FDPRODUCT INFO: [SKU_CODE]^FS\n^FO40,85^A0N,26,26^FDLocation: [LOC_NAME]^FS\n^FO40,125^A0N,26,26^FDBatch: [BATCH]^FS\n^FO40,175^BY2^BCN,85,Y,N,N^FD[SKU_CODE]^FS\n^FO40,285^A0N,20,20^FDPRIQI INDUSTRIAL DISPATCH^FS\n^XZ".to_string();
        
        let initial_templates = vec![
            Template { id: 1, name: "Etiqueta de Matéria Prima".into(), kind: "shipping".into(), size: "4 × 6 in".into(), zpl: zpl_shipping.clone() },
            Template { id: 2, name: "Etiqueta de Tipo de Resina".into(), kind: "barcode".into(), size: "2 × 1 in".into(), zpl: zpl_barcode.clone() },
            Template { id: 3, name: "Product Info".into(), kind: "product".into(), size: "3 × 2 in".into(), zpl: zpl_product.clone() },
        ];
        
        let printers = vec![
            Printer { name: "SATO WS408 SEPL".into(), driver_name: "SATO WS408 SEPL".into(), port_name: "USB005".into(), status: 0 },
            Printer { name: "Zebra ZT411 Industrial".into(), driver_name: "ZDesigner ZT411-203dpi ZPL".into(), port_name: "192.168.50.54".into(), status: 0 },
            Printer { name: "RICOH SP 3710SF PCL 6".into(), driver_name: "RICOH SP 3710SF PCL 6".into(), port_name: "AMX-SOP".into(), status: 0 },
        ];
        
        let default_ds = Dataset {
            id: "ds-default".into(),
            name: "Default Inventory".into(),
            format: "Built-in".into(),
            columns: vec![
                Column { key: "location".into(), name: "Location / Bin".into() },
                Column { key: "sku".into(), name: "SKU Identifier".into() },
            ],
            records: initial_records,
        };
        
        Self {
            datasets: vec![default_ds],
            selected_dataset_id: "ds-default".into(),
            templates: initial_templates,
            selected_template_id: 1,
            selected_record_id: Some(2),
            search_term: "".into(),
            zpl: zpl_shipping,
            copies: 3,
            printers,
            selected_printer_name: "SATO WS408 SEPL".into(),
            printer_connection_status: "unknown".into(),
            notice: "Ready to print".into(),
            is_printing: false,
            toast_message: None,
        }
    }
    
    pub fn get_active_dataset(&self) -> Option<&Dataset> {
        self.datasets.iter().find(|d| d.id == self.selected_dataset_id)
    }
    
    pub fn get_active_record(&self) -> Option<&Record> {
        self.get_active_dataset()?.records.iter().find(|r| Some(r.id) == self.selected_record_id)
    }
    
    pub fn get_active_template(&self) -> Option<&Template> {
        self.templates.iter().find(|t| t.id == self.selected_template_id)
    }
    
    pub fn get_active_printer(&self) -> Option<&Printer> {
        self.printers.iter().find(|p| p.name == self.selected_printer_name)
    }
}

