#![no_std]
#![no_main]

use core::arch::asm;
use core::ptr;
use cortex_m as _;
use rtt_target::{rprintln, rtt_init_print};

unsafe extern "C" {
    fn Reset_Handler();
    fn NMI_Handler();
    fn HardFault_Handler();
    fn MemManage_Handler();
    fn BusFault_Handler();
    fn UsageFault_Handler();
    fn SVC_Handler();
    fn PendSV_Handler();
    fn SysTick_Handler();
    fn SUPC_Handler();
    fn RSTC_Handler();
    fn RTC_Handler();
    fn RTT_Handler();
    fn WDT_Handler();
    fn PMC_Handler();
    fn EFC0_Handler();
    fn EFC1_Handler();
    fn UART_Handler();
    fn SMC_Handler();
    fn SDRAMC_Handler();
    fn PIOA_Handler();
    fn PIOB_Handler();
    fn PIOC_Handler();
    fn PIOD_Handler();
    fn PIOE_Handler();
    fn PIOF_Handler();
    fn USART0_Handler();
    fn USART1_Handler();
    fn USART2_Handler();
    fn USART3_Handler();
    fn HSMCI_Handler();
    fn TWI0_Handler();
    fn TWI1_Handler();
    fn SPI0_Handler();
    fn SPI1_Handler();
    fn SSC_Handler();
    fn TC0_Handler();
    fn TC1_Handler();
    fn TC2_Handler();
    fn TC3_Handler();
    fn TC4_Handler();
    fn TC5_Handler();
    fn TC6_Handler();
    fn TC7_Handler();
    fn TC8_Handler();
    fn PWM_Handler();
    fn ADC_Handler();
    fn DACC_Handler();
    fn DMAC_Handler();
    fn UOTGHS_Handler();
    fn TRNG_Handler();
    fn EMAC_Handler();
    fn CAN0_Handler();
    fn CAN1_Handler();

    // these sections should be aligned to 4 byte boundaries in the linker script
    static _sdata: u32;
    static _edata: u32;
    static _ldata: u32;
    static _szdata: u32;
    static _sbss: u32;
    static _ebss: u32;
    //static _szbss: *const u32;
}

#[unsafe(no_mangle)]
pub extern "C" fn Default_Handler() -> ! {
    panic!("DefaultHandler");
}

#[unsafe(no_mangle)]
pub extern "C" fn Reset() -> ! {
    unsafe extern "Rust" {
        fn main() -> !;
    }

    unsafe {
        // zero fill .bss
        {
            let count = (&_ebss as *const u32).offset_from_unsigned(&_sbss as *const u32);

            ptr::write_bytes(&_sbss as *const u32 as *mut u32, 0, count);
            //ptr::write_bytes(&_sbss as *const u32 as *mut u32, 0, *_szbss as usize);
        }

        // initialize the RAM .data section from the LMA/flash address of the stored .data section
        {
            let count = (&_edata as *const u32).offset_from_unsigned(&_sdata as *const u32) as usize;

            ptr::copy_nonoverlapping(&_ldata as *const u32, &_sdata as *const u32 as *mut u32, count);
            //ptr::copy_nonoverlapping(&_ldata as *const u32, &_sdata as *const u32 as *mut u32, _szdata as usize);
        }

        let scb_vtor = 0xE000_ED08_u32;

        // set the base address of the vector table
        // NOTE: this address is the base address of flash bank 0
        // if you boot from bank 1 then you need to change this to 0x000C_0000
        ptr::write(scb_vtor as *mut u32, 0x0008_0000);

        main()
    }
}

pub union Vector {
    reserved: u32,
    handler: unsafe extern "C" fn(),
}

#[unsafe(link_section = ".vector_table.exceptions")]
#[unsafe(no_mangle)]
pub static EXCEPTIONS: [Vector; 15] = [
    Vector { handler: Reset_Handler },
    Vector { handler: NMI_Handler },
    Vector { handler: HardFault_Handler },
    Vector { handler: MemManage_Handler },
    Vector { handler: BusFault_Handler },
    Vector {
        handler: UsageFault_Handler,
    },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { reserved: 0 },
    Vector { handler: SVC_Handler },
    Vector { reserved: 0 }, // the dumped code uses DebugMon_Handler but the datasheet says this is
                            // reserved
    Vector { reserved: 0 },
    Vector { handler: PendSV_Handler },
    Vector { handler: SysTick_Handler },
];

#[unsafe(link_section = ".vector_table.interrupts")]
#[unsafe(no_mangle)]
pub static INTERRUPTS: [Vector; 45] = [
    Vector { handler: SUPC_Handler },
    Vector { handler: RSTC_Handler },
    Vector { handler: RTC_Handler },
    Vector { handler: RTT_Handler },
    Vector { handler: WDT_Handler },
    Vector { handler: PMC_Handler },
    Vector { handler: EFC0_Handler },
    Vector { handler: EFC1_Handler },
    Vector { handler: UART_Handler },
    Vector { handler: SMC_Handler },
    Vector { handler: SDRAMC_Handler },
    Vector { handler: PIOA_Handler },
    Vector { handler: PIOB_Handler },
    Vector { handler: PIOC_Handler },
    Vector { handler: PIOD_Handler },
    Vector { handler: PIOE_Handler },
    Vector { handler: PIOF_Handler },
    Vector { handler: USART0_Handler },
    Vector { handler: USART1_Handler },
    Vector { handler: USART2_Handler },
    Vector { handler: USART3_Handler },
    Vector { handler: HSMCI_Handler },
    Vector { handler: TWI0_Handler },
    Vector { handler: TWI1_Handler },
    Vector { handler: SPI0_Handler },
    Vector { handler: SPI1_Handler },
    Vector { handler: SSC_Handler },
    Vector { handler: TC0_Handler },
    Vector { handler: TC1_Handler },
    Vector { handler: TC2_Handler },
    Vector { handler: TC3_Handler },
    Vector { handler: TC4_Handler },
    Vector { handler: TC5_Handler },
    Vector { handler: TC6_Handler },
    Vector { handler: TC7_Handler },
    Vector { handler: TC8_Handler },
    Vector { handler: PWM_Handler },
    Vector { handler: ADC_Handler },
    Vector { handler: DACC_Handler },
    Vector { handler: DMAC_Handler },
    Vector { handler: UOTGHS_Handler },
    Vector { handler: TRNG_Handler },
    Vector { handler: EMAC_Handler },
    Vector { handler: CAN0_Handler },
    Vector { handler: CAN1_Handler },
];

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

const LOW_BOUND: u32 = 5;
static mut VAL1: u32 = 32;
static mut VAL2: u32 = 77;

#[unsafe(no_mangle)]
pub fn main() -> ! {
    // LEDs are B27, A21, C30
    // have an additional pin tied to the logic analyzer using A20
    rtt_init_print!();

    rprintln!("ahoy");

    let pioa_peripheral_id = 1 << 11; // PIOA
    let piob_peripheral_id = 1 << 12; // PIOA
    let pin_a = (1 << 20) | (1 << 21);
    let pin_b = 1 << 27;
    let piob = 0x400e_1000 as *mut u32; // PIOB
    let pioa = 0x400e_0e00 as *mut u32; // PIOA
    let pmc = 0x400e_0600 as *mut u32;
    let wdt = 0x400e_1a50 as *mut u32;
    let pmc_pcer0 = pmc.wrapping_byte_add(0x10);
    let pioa_per = pioa.wrapping_byte_add(0);
    let pioa_oer = pioa.wrapping_byte_add(0x10);
    let pioa_sodr = pioa.wrapping_byte_add(0x30);
    let pioa_codr = pioa.wrapping_byte_add(0x34);
    let piob_per = piob.wrapping_byte_add(0);
    let piob_oer = piob.wrapping_byte_add(0x10);
    let piob_sodr = piob.wrapping_byte_add(0x30);
    let piob_codr = piob.wrapping_byte_add(0x34);
    let wdt_mr = wdt.wrapping_byte_add(0x04);

    unsafe {
        //ptr::write_volatile(wdt_mr, 1 << 15); // disable watchdog timer
        //ptr::write_volatile(pmc_pcer0, pioa_peripheral_id | piob_peripheral_id); // enable PIO clock
        //ptr::write_volatile(pioa_per, pin_a); // enable pin as PIO, not peripheral controlled
        //ptr::write_volatile(pioa_oer, pin_a); // enable pin as output
        //ptr::write_volatile(piob_per, pin_b); // enable pin as PIO, not peripheral controlled
        //ptr::write_volatile(piob_oer, pin_b); // enable pin as output
        //
        ptr::write(wdt_mr, 1 << 15); // disable watchdog timer
        ptr::write(pmc_pcer0, pioa_peripheral_id | piob_peripheral_id); // enable PIO clock
        ptr::write(pioa_per, pin_a); // enable pin as PIO, not peripheral controlled
        ptr::write(pioa_oer, pin_a); // enable pin as output
        ptr::write(piob_per, pin_b); // enable pin as PIO, not peripheral controlled
        ptr::write(piob_oer, pin_b); // enable pin as output
    }

    let mut counter: u64 = 0;
    let delay = 10000;

    loop {
        counter = counter.saturating_add(1);
        rprintln!("{}", counter);

        unsafe {
            VAL2 = VAL2.saturating_add(4).clamp(LOW_BOUND, VAL1);
            VAL1 = VAL1.saturating_add(15);

            // the A21 and C30 LEDs have inverted logic
            // so writnig them as 1 clears them, but B27 should work normally
            //*pioa_sodr = pin_a;
            //*piob_sodr = pin_b;
            ptr::write(pioa_sodr, pin_a);
            ptr::write(piob_sodr, pin_b);
            //ptr::write_volatile(pioa_sodr, pin_a);
            //ptr::write_volatile(piob_sodr, pin_b);

            for _ in 0..delay {
                asm!("nop");
            }

            //*pioa_codr = pin_a;
            //*piob_codr = pin_b;
            ptr::write(pioa_codr, pin_a);
            ptr::write(piob_codr, pin_b);
            //ptr::write_volatile(pioa_codr, pin_a);
            //ptr::write_volatile(piob_codr, pin_b);

            for _ in 0..delay {
                asm!("nop");
            }
        }
    }
}

