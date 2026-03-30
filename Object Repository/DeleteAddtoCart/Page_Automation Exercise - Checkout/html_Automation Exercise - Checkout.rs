<?xml version="1.0" encoding="UTF-8"?>
<WebElementEntity>
   <description></description>
   <name>html_Automation Exercise - Checkout</name>
   <tag></tag>
   <elementGuidId>5f414234-ba18-4e4d-8232-34f09caaab87</elementGuidId>
   <selectorCollection>
      <entry>
         <key>XPATH</key>
         <value>//*[@lang = 'en']</value>
      </entry>
      <entry>
         <key>CSS</key>
         <value>[lang=&quot;en&quot;]</value>
      </entry>
   </selectorCollection>
   <selectorMethod>XPATH</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>true</useRalativeImagePath>
   <webElementProperties>
      <isSelected>false</isSelected>
      <matchCondition>equals</matchCondition>
      <name>tag</name>
      <type>Main</type>
      <value>html</value>
      <webElementGuid>4f2d7889-0578-4318-9ad1-1ad7ecba78e3</webElementGuid>
   </webElementProperties>
   <webElementProperties>
      <isSelected>false</isSelected>
      <matchCondition>equals</matchCondition>
      <name>lang</name>
      <type>Main</type>
      <value>en</value>
      <webElementGuid>f580cdb5-f653-4c9d-bfc6-c295e28b3a64</webElementGuid>
   </webElementProperties>
   <webElementProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>text</name>
      <type>Main</type>
      <value>
    
    
    
	
	
	

    Automation Exercise - Checkout

	

	
    
    
    
	
	
	
	

    
    
    
    
    
    

	


	
          /* Extra small devices (phones, 600px and down) */
            @media only screen and (max-width: 600px) {
				.product_image {
					margin-left: -25px;
				}

				.cart_delete {
					display: block;
					margin-right: 0px;
					overflow: hidden;
				}
            }

            /* Small devices (portrait tablets and large phones, 600px and up) */
            @media only screen and (min-width: 600px) and (max-width: 768px) {

            }

            /* Medium devices (landscape tablets, 768px and up) */
            @media only screen and (min-width: 768px) {

            }

            /* Large devices (laptops/desktops, 992px and up) */
            @media only screen and (min-width: 992px) {
            	.check_out {
					margin-left: 900px;
					margin-top: -30px;
            	}
            }

            /* Extra large devices (large laptops and desktops, 1200px and up) */
            @media only screen and (min-width: 1200px) {
				.check_out {
					margin-left: 900px;
					margin-top: -30px;
            	}
            }
      








	
		
			
				
					
						
							
						
					
					
						
							
								 Home
								 Products
								 Cart
								
								 Logout
								 Delete Account
								
								 Test Cases
								 API Testing
								 Video Tutorials
								 Contact us
								
								 Logged in as Alan
								
							
						
					
				
			
		
	

	
		
			
				
				  Home
				  Shopping Cart
				
			

			
			
				
					
						
							Proceed To Checkout
						
					
				

				
			
				
					
						
							
								
							
							Checkout
						
						
							Register / Login account to proceed on checkout.
							Register / Login
						
						
							Continue On Cart
						
					
				
			
			
			

			
			
				
					
						
							Item
							Description
							Price
							Quantity
							Total
							
						
					
					

						
						
							
								
							
							
								Blue Top
								Women > Tops
							
							
								Rs. 500
							
							
								2
							
							
								Rs. 1000
							
							
								
							
						
						
					
				

			

				
					
					Cart is empty! Click here to buy products.
					
				
			
		
	

	
		
			
				
					
						
							You have been successfully subscribed!
						
					
					
						
							Subscription
							
								
								
								
								Get the most recent updates from our site and be updated your self...
							
						
					
				
			
		
		
			
				
					Copyright © 2021 All rights reserved
				
			
		
	

    
	
    
    
    
	
	
	
		$(&quot;.check_out&quot;).on(&quot;click&quot;, function() {
			var logged_in_user = &quot;1457591&quot;;
			if (logged_in_user) {
				window.location = '/checkout';
			} else {
				$('#checkoutModal').removeClass('fade');
           	 	$('#checkoutModal').addClass('show');
			}
		});

		$('.close-checkout-modal').on('click', function() {
			$('#checkoutModal').removeClass('show');
			$('#checkoutModal').addClass('fade');
		});
	


</value>
      <webElementGuid>28a5e613-5574-4a09-a1f2-6d499ed95c3f</webElementGuid>
   </webElementProperties>
   <webElementProperties>
      <isSelected>false</isSelected>
      <matchCondition>equals</matchCondition>
      <name>parent</name>
      <type>Main</type>
      <value>md5.v1-cbb33e1b714e298e30398b7f6cbbad65</value>
      <webElementGuid>b188716b-3214-4498-b8fa-b07f4b3db45b</webElementGuid>
   </webElementProperties>
   <webElementProperties>
      <isSelected>false</isSelected>
      <matchCondition>equals</matchCondition>
      <name>xpath</name>
      <type>Main</type>
      <value>//*[@lang = 'en']</value>
      <webElementGuid>2dfb0962-a86c-4fcd-8fbc-104a1c96b8e0</webElementGuid>
   </webElementProperties>
   <webElementXpaths>
      <isSelected>false</isSelected>
      <matchCondition>equals</matchCondition>
      <name>xpath:attributes</name>
      <type>Main</type>
      <value>//*[@lang = 'en']</value>
      <webElementGuid>47328219-b1ea-46bd-b263-9e952b0537f5</webElementGuid>
   </webElementXpaths>
   <webElementXpaths>
      <isSelected>false</isSelected>
      <matchCondition>equals</matchCondition>
      <name>xpath:customAttributes</name>
      <type>Main</type>
      <value>//html[(text() = concat(&quot;
    
    
    
	
	
	

    Automation Exercise - Checkout

	

	
    
    
    
	
	
	
	

    
    
    
    
    
    

	


	
          /* Extra small devices (phones, 600px and down) */
            @media only screen and (max-width: 600px) {
				.product_image {
					margin-left: -25px;
				}

				.cart_delete {
					display: block;
					margin-right: 0px;
					overflow: hidden;
				}
            }

            /* Small devices (portrait tablets and large phones, 600px and up) */
            @media only screen and (min-width: 600px) and (max-width: 768px) {

            }

            /* Medium devices (landscape tablets, 768px and up) */
            @media only screen and (min-width: 768px) {

            }

            /* Large devices (laptops/desktops, 992px and up) */
            @media only screen and (min-width: 992px) {
            	.check_out {
					margin-left: 900px;
					margin-top: -30px;
            	}
            }

            /* Extra large devices (large laptops and desktops, 1200px and up) */
            @media only screen and (min-width: 1200px) {
				.check_out {
					margin-left: 900px;
					margin-top: -30px;
            	}
            }
      








	
		
			
				
					
						
							
						
					
					
						
							
								 Home
								 Products
								 Cart
								
								 Logout
								 Delete Account
								
								 Test Cases
								 API Testing
								 Video Tutorials
								 Contact us
								
								 Logged in as Alan
								
							
						
					
				
			
		
	

	
		
			
				
				  Home
				  Shopping Cart
				
			

			
			
				
					
						
							Proceed To Checkout
						
					
				

				
			
				
					
						
							
								
							
							Checkout
						
						
							Register / Login account to proceed on checkout.
							Register / Login
						
						
							Continue On Cart
						
					
				
			
			
			

			
			
				
					
						
							Item
							Description
							Price
							Quantity
							Total
							
						
					
					

						
						
							
								
							
							
								Blue Top
								Women > Tops
							
							
								Rs. 500
							
							
								2
							
							
								Rs. 1000
							
							
								
							
						
						
					
				

			

				
					
					Cart is empty! Click here to buy products.
					
				
			
		
	

	
		
			
				
					
						
							You have been successfully subscribed!
						
					
					
						
							Subscription
							
								
								
								
								Get the most recent updates from our site and be updated your self...
							
						
					
				
			
		
		
			
				
					Copyright © 2021 All rights reserved
				
			
		
	

    
	
    
    
    
	
	
	
		$(&quot;.check_out&quot;).on(&quot;click&quot;, function() {
			var logged_in_user = &quot;1457591&quot;;
			if (logged_in_user) {
				window.location = &quot; , &quot;'&quot; , &quot;/checkout&quot; , &quot;'&quot; , &quot;;
			} else {
				$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).removeClass(&quot; , &quot;'&quot; , &quot;fade&quot; , &quot;'&quot; , &quot;);
           	 	$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).addClass(&quot; , &quot;'&quot; , &quot;show&quot; , &quot;'&quot; , &quot;);
			}
		});

		$(&quot; , &quot;'&quot; , &quot;.close-checkout-modal&quot; , &quot;'&quot; , &quot;).on(&quot; , &quot;'&quot; , &quot;click&quot; , &quot;'&quot; , &quot;, function() {
			$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).removeClass(&quot; , &quot;'&quot; , &quot;show&quot; , &quot;'&quot; , &quot;);
			$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).addClass(&quot; , &quot;'&quot; , &quot;fade&quot; , &quot;'&quot; , &quot;);
		});
	


&quot;) or . = concat(&quot;
    
    
    
	
	
	

    Automation Exercise - Checkout

	

	
    
    
    
	
	
	
	

    
    
    
    
    
    

	


	
          /* Extra small devices (phones, 600px and down) */
            @media only screen and (max-width: 600px) {
				.product_image {
					margin-left: -25px;
				}

				.cart_delete {
					display: block;
					margin-right: 0px;
					overflow: hidden;
				}
            }

            /* Small devices (portrait tablets and large phones, 600px and up) */
            @media only screen and (min-width: 600px) and (max-width: 768px) {

            }

            /* Medium devices (landscape tablets, 768px and up) */
            @media only screen and (min-width: 768px) {

            }

            /* Large devices (laptops/desktops, 992px and up) */
            @media only screen and (min-width: 992px) {
            	.check_out {
					margin-left: 900px;
					margin-top: -30px;
            	}
            }

            /* Extra large devices (large laptops and desktops, 1200px and up) */
            @media only screen and (min-width: 1200px) {
				.check_out {
					margin-left: 900px;
					margin-top: -30px;
            	}
            }
      








	
		
			
				
					
						
							
						
					
					
						
							
								 Home
								 Products
								 Cart
								
								 Logout
								 Delete Account
								
								 Test Cases
								 API Testing
								 Video Tutorials
								 Contact us
								
								 Logged in as Alan
								
							
						
					
				
			
		
	

	
		
			
				
				  Home
				  Shopping Cart
				
			

			
			
				
					
						
							Proceed To Checkout
						
					
				

				
			
				
					
						
							
								
							
							Checkout
						
						
							Register / Login account to proceed on checkout.
							Register / Login
						
						
							Continue On Cart
						
					
				
			
			
			

			
			
				
					
						
							Item
							Description
							Price
							Quantity
							Total
							
						
					
					

						
						
							
								
							
							
								Blue Top
								Women > Tops
							
							
								Rs. 500
							
							
								2
							
							
								Rs. 1000
							
							
								
							
						
						
					
				

			

				
					
					Cart is empty! Click here to buy products.
					
				
			
		
	

	
		
			
				
					
						
							You have been successfully subscribed!
						
					
					
						
							Subscription
							
								
								
								
								Get the most recent updates from our site and be updated your self...
							
						
					
				
			
		
		
			
				
					Copyright © 2021 All rights reserved
				
			
		
	

    
	
    
    
    
	
	
	
		$(&quot;.check_out&quot;).on(&quot;click&quot;, function() {
			var logged_in_user = &quot;1457591&quot;;
			if (logged_in_user) {
				window.location = &quot; , &quot;'&quot; , &quot;/checkout&quot; , &quot;'&quot; , &quot;;
			} else {
				$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).removeClass(&quot; , &quot;'&quot; , &quot;fade&quot; , &quot;'&quot; , &quot;);
           	 	$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).addClass(&quot; , &quot;'&quot; , &quot;show&quot; , &quot;'&quot; , &quot;);
			}
		});

		$(&quot; , &quot;'&quot; , &quot;.close-checkout-modal&quot; , &quot;'&quot; , &quot;).on(&quot; , &quot;'&quot; , &quot;click&quot; , &quot;'&quot; , &quot;, function() {
			$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).removeClass(&quot; , &quot;'&quot; , &quot;show&quot; , &quot;'&quot; , &quot;);
			$(&quot; , &quot;'&quot; , &quot;#checkoutModal&quot; , &quot;'&quot; , &quot;).addClass(&quot; , &quot;'&quot; , &quot;fade&quot; , &quot;'&quot; , &quot;);
		});
	


&quot;))]</value>
      <webElementGuid>147e6bad-c3d8-4857-ae8f-328adbdbe326</webElementGuid>
   </webElementXpaths>
</WebElementEntity>
